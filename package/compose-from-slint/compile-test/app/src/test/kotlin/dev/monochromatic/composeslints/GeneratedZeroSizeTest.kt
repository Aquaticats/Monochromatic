// What: draws the generated zero_size example and checks the pixels a listener sees when a width or height is 0.
// Why: Slint draws nothing for a written 0 px length, while a size never written still fills its parent, and
// Compose must draw the same in a plain parent and in a layout.
package dev.monochromatic.composeslints

// What: `android.graphics.Bitmap` holds the captured Compose picture's pixel grid.
// Why: every check reads the drawn colour at a place a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// // Bitmap comes from the Compose capture.
// ```
import android.graphics.Bitmap
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` hold the generated window at its written size.
// Why: the captured picture must have the example's 120 by 120 logical size.
//
// In TS you'd write (pseudocode):
// ```ts
// // Box and requiredSize from Compose foundation layout.
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme` supplies the app's Material defaults around the generated window.
// Why: generated screens draw inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// // MaterialTheme from Compose material3.
// ```
import androidx.compose.material3.MaterialTheme
// What: `Modifier` carries the fixed logical size around the generated window.
// Why: the captured picture must match the example's written size.
//
// In TS you'd write (pseudocode):
// ```ts
// // Modifier from Compose ui.
// ```
import androidx.compose.ui.Modifier
// What: `asAndroidBitmap` and `captureToImage` read the drawn Compose picture.
// Why: the checks scan drawn pixels, not layout values behind them.
//
// In TS you'd write (pseudocode):
// ```ts
// // captureToImage and asAndroidBitmap from Compose ui test and graphics.
// ```
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.test.captureToImage
// What: `createComposeRule` and `onRoot` host and capture the generated window.
// Why: the real Compose renderer must measure and draw the generated Kotlin.
//
// In TS you'd write (pseudocode):
// ```ts
// // createComposeRule and onRoot from Compose ui test.
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
// What: `dp` converts the example's logical size to Compose's size modifier.
// Why: the example window is written in logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// // dp from Compose ui unit.
// ```
import androidx.compose.ui.unit.dp
// What: the generated example and its state class under test.
// Why: the test draws the exact Kotlin the generator wrote from `zero_size.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { ZeroSize, ZeroSizeState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.ZeroSize
import dev.monochromatic.composeslints.screens.ZeroSizeState
// What: `assertTrue`, `Rule`, `Test` and Robolectric supply the test runner and native graphics.
// Why: the drawn pixels come from Robolectric's native renderer on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit and Robolectric imports.
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
// What: `abs` measures the channel difference against the wanted colour.
// Why: a small tolerance absorbs antialiasing while still catching a fill drawn where nothing belongs.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { abs } from 'kotlin.math';
// ```
import kotlin.math.abs

// What: `WINDOW_SIZE_DP` is the example window's width and height in logical pixels.
// Why: the test captures that square and samples its written places.
private const val WINDOW_SIZE_DP: Int = 120

// What: `BAR_SIZE_PX` is the non-zero drawn width and height the state starts with.
// Why: the test compares a 20 px coloured bar with the same bar at 0 px.
private const val BAR_SIZE_PX: Int = 20

// What: `WHITE` is the window's background colour.
// Why: a released bar leaves the white window behind where its fill used to be.
private const val WHITE: Int = android.graphics.Color.WHITE

// What: `RED` is the plain-parent width bar's colour.
// Why: the plain parent's width bar is drawn directly in the window.
private const val RED: Int = android.graphics.Color.rgb(255, 0, 0)

// What: `GREEN` is the plain-parent height bar's colour.
// Why: the plain parent's height bar is drawn directly in the window.
private const val GREEN: Int = android.graphics.Color.rgb(0, 255, 0)

// What: `BLUE` is the layout's width bar colour.
// Why: the layout's width bar is a cell inside a row layout.
private const val BLUE: Int = android.graphics.Color.rgb(0, 0, 255)

// What: `MAGENTA` is the layout's height bar colour.
// Why: the layout's height bar is a cell inside a row layout.
private const val MAGENTA: Int = android.graphics.Color.rgb(255, 0, 255)

// What: `ORANGE` is the fill of the rectangle with no written width or height.
// Why: that rectangle must keep filling its 30 px parent after the change.
private const val ORANGE: Int = android.graphics.Color.rgb(255, 165, 0)

// What: `assertPixel` checks one drawn pixel against a wanted colour.
// Why: a failure names the place and the colour actually drawn there.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertPixel(bitmap: Bitmap, x: number, y: number, expected: number, name: string): void { ... }
// ```
private fun assertPixel(
    bitmap: Bitmap,
    x: Int,
    y: Int,
    expected: Int,
    name: String,
) {
    // The colour drawn at this place.
    val pixel = bitmap.getPixel(x, y)
    // The total channel difference from the wanted colour.
    val difference = abs(android.graphics.Color.red(pixel) - android.graphics.Color.red(expected)) +
        abs(android.graphics.Color.green(pixel) - android.graphics.Color.green(expected)) +
        abs(android.graphics.Color.blue(pixel) - android.graphics.Color.blue(expected))
    // A difference over 12 means another fill or no fill was drawn there.
    assertTrue(
        "$name: pixel at ($x, $y) was #${Integer.toHexString(pixel)}, wanted #${Integer.toHexString(expected)}",
        difference <= 12,
    )
}

// What: `GeneratedZeroSizeTest` checks drawn pixels when a width or height is 0.
// Why: a 0 px element must draw nothing in a plain parent and in a layout, while an unassigned size still fills.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedZeroSizeTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test captures the drawn picture from the real renderer.
    @get:Rule
    val rule = createComposeRule()

    // What: `show` draws the generated window at its written logical size.
    // Why: the captured picture then matches the example's 120 by 120 dp window at density 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function show(state: ZeroSizeState): void { rule.setContent(...); rule.waitForIdle(); }
    // ```
    private fun show(state: ZeroSizeState) {
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(WINDOW_SIZE_DP.dp, WINDOW_SIZE_DP.dp)) {
                    ZeroSize(state)
                }
            }
        }
        rule.waitForIdle()
    }

    // What: `picture` captures the drawn root as a pixel grid.
    // Why: each check samples the pixels a listener sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function picture(): Bitmap { return rule.onRoot().captureToImage().asAndroidBitmap(); }
    // ```
    private fun picture(): Bitmap = rule.onRoot().captureToImage().asAndroidBitmap()

    // What: `aWidthOfZeroDrawsNothingInAPlainParentAndInALayout` turns the width to 0 and back.
    // Why: a listener sees the red and blue bars disappear at 0 px, also not fill their parent, and return at 20 px.
    @Test
    fun aWidthOfZeroDrawsNothingInAPlainParentAndInALayout() {
        // The generated state whose width property the test changes.
        val state = ZeroSizeState()
        // Draw the example before changing the width.
        show(state)
        // The plain-parent red bar fills its 20 px place and the layout's blue bar its cell.
        var bitmap = picture()
        assertPixel(bitmap, 20, 20, RED, "the plain parent's width bar is drawn at 20 px")
        assertPixel(bitmap, 20, 60, BLUE, "the layout's width bar is drawn at 20 px")
        // Set the width to 0 px and wait for the layout and draw pass to settle.
        rule.runOnIdle { state.barWidth.set(0f) }
        rule.waitForIdle()
        // Neither a width bar nor the rest of its parent is painted at 0 px.
        bitmap = picture()
        assertPixel(bitmap, 20, 20, WHITE, "the plain parent's width bar draws nothing at 0 px")
        assertPixel(bitmap, 100, 20, WHITE, "the plain parent's width bar does not fill its parent at 0 px")
        assertPixel(bitmap, 20, 60, WHITE, "the layout's width bar draws nothing at 0 px")
        assertPixel(bitmap, 100, 60, WHITE, "the layout's width bar does not fill its layout at 0 px")
        // Set the width back to 20 px and wait for the layout and draw pass to settle.
        rule.runOnIdle { state.barWidth.set(BAR_SIZE_PX.toFloat()) }
        rule.waitForIdle()
        // Both width bars are painted again at their 20 px places.
        bitmap = picture()
        assertPixel(bitmap, 20, 20, RED, "the plain parent's width bar returns at 20 px")
        assertPixel(bitmap, 20, 60, BLUE, "the layout's width bar returns at 20 px")
    }

    // What: `aHeightOfZeroDrawsNothingInAPlainParentAndInALayout` turns the height to 0 and back.
    // Why: a listener sees the green and magenta bars disappear at 0 px, also not fill their parent, and return at 20 px.
    @Test
    fun aHeightOfZeroDrawsNothingInAPlainParentAndInALayout() {
        // The generated state whose height property the test changes.
        val state = ZeroSizeState()
        // Draw the example before changing the height.
        show(state)
        // The plain-parent green bar fills its 20 px place and the layout's magenta bar its cell.
        var bitmap = picture()
        assertPixel(bitmap, 50, 20, GREEN, "the plain parent's height bar is drawn at 20 px")
        assertPixel(bitmap, 20, 100, MAGENTA, "the layout's height bar is drawn at 20 px")
        // Set the height to 0 px and wait for the layout and draw pass to settle.
        rule.runOnIdle { state.barHeight.set(0f) }
        rule.waitForIdle()
        // Neither a height bar nor the rest of its parent is painted at 0 px.
        bitmap = picture()
        assertPixel(bitmap, 50, 20, WHITE, "the plain parent's height bar draws nothing at 0 px")
        assertPixel(bitmap, 50, 100, WHITE, "the plain parent's height bar does not fill its parent at 0 px")
        assertPixel(bitmap, 20, 100, WHITE, "the layout's height bar draws nothing at 0 px")
        assertPixel(bitmap, 20, 112, WHITE, "the layout's height bar does not fill its layout at 0 px")
        // Set the height back to 20 px and wait for the layout and draw pass to settle.
        rule.runOnIdle { state.barHeight.set(BAR_SIZE_PX.toFloat()) }
        rule.waitForIdle()
        // Both height bars are painted again at their 20 px places.
        bitmap = picture()
        assertPixel(bitmap, 50, 20, GREEN, "the plain parent's height bar returns at 20 px")
        assertPixel(bitmap, 20, 100, MAGENTA, "the layout's height bar returns at 20 px")
    }

    // What: `anUnassignedSizeStillFillsItsParent` checks a rectangle with no written width or height.
    // Why: Slint fills its parent for an unassigned axis, and the change must keep that.
    @Test
    fun anUnassignedSizeStillFillsItsParent() {
        // The generated state with the default 20 px bar sizes.
        val state = ZeroSizeState()
        // Draw the example unchanged.
        show(state)
        // The rectangle with no written size fills its 30 px parent around the middle.
        val bitmap = picture()
        assertPixel(bitmap, 95, 25, ORANGE, "a rectangle with no written size fills its parent")
        assertPixel(bitmap, 82, 12, ORANGE, "a rectangle with no written size reaches its parent's corner")
    }
}
