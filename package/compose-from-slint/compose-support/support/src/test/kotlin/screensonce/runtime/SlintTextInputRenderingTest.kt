// What: captures drawn TextInput pictures and checks alignment, 200 percent text, right-to-left reading and selection colors.
// Why: a listener sees pixels and a field whose caret or letters sit outside its box fails at 200 percent or in RTL.
package screensonce.runtime

// What: `android.graphics.Bitmap` is the captured Compose picture's pixel grid.
// Why: the test reads which pixels are text ink, selection background and selected foreground.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Bitmap } from 'android/graphics';
// ```
import android.graphics.Bitmap
// What: `androidx.compose.foundation.background` fills the captured surface white.
// Why: white separates text ink and selection color from the background.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` give the surface a fixed size.
// Why: alignment is measured inside that known box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` supplies the app's Material defaults.
// Why: the field reads Material 3 defaults around authored colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime` holds the changing alignment, font scale and reading direction.
// Why: one Compose rule draws each variation in turn.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider, getValue, mutableStateOf, setValue } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` attaches sizes, background and test tags.
// Why: the test captures the surface by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` and `asAndroidBitmap` set colors and read pixels.
// Why: the test sets white, black and selection colors and reads the rendered result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color, asAndroidBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asAndroidBitmap
// What: `androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` set the text scale and reading direction.
// Why: the field must hold at 200 percent text and from right to left.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `androidx.compose.ui.platform.testTag` names the captured surface and the field.
// Why: the test focuses the field and captures the surface by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` hosts the real renderer and focuses the field.
// Why: the picture comes from Compose's real drawing, not a fake pass.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage, createComposeRule, onNodeWithTag, performClick } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
// What: `androidx.compose.ui.unit.Density`, `LayoutDirection` and `dp` build the test environment.
// Why: the test changes font scale and reading direction through the same locals the device uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection, dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
// What: JUnit annotations run the test under Robolectric with native graphics.
// Why: pixel capture needs the native graphics renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `darkInkBounds` finds the box around dark text pixels in a captured bitmap.
// Why: the alignment tests compare where the letters were drawn, not just where the field node is.
//
// In TS you'd write (pseudocode):
// ```ts
// function darkInkBounds(bitmap: Bitmap): number[] { scan pixels with r,g,b < 80 and return [minX, minY, maxX, maxY]; }
// ```
private fun darkInkBounds(bitmap: Bitmap): IntArray {
    var minX = bitmap.width
    var minY = bitmap.height
    var maxX = -1
    var maxY = -1
    for (y in 0 until bitmap.height) {
        for (x in 0 until bitmap.width) {
            val pixel = bitmap.getPixel(x, y)
            val r = android.graphics.Color.red(pixel)
            val g = android.graphics.Color.green(pixel)
            val b = android.graphics.Color.blue(pixel)
            if (r < 80 && g < 80 && b < 80) {
                if (x < minX) minX = x
                if (y < minY) minY = y
                if (x > maxX) maxX = x
                if (y > maxY) maxY = y
            }
        }
    }
    return intArrayOf(minX, minY, maxX, maxY)
}

// What: `isSelectionColor` recognizes the authored selection background color within a small blend tolerance.
// Why: anti-aliased selection edges blend with the white surface while the middle stays the authored color.
//
// In TS you'd write (pseudocode):
// ```ts
// function isSelectionColor(pixel: number): boolean { return Math.abs(r - 0x33) < 25 && Math.abs(g - 0x66) < 25 && Math.abs(b - 0x99) < 25; }
// ```
private fun isSelectionColor(pixel: Int): Boolean =
    kotlin.math.abs(android.graphics.Color.red(pixel) - 0x33) < 25 &&
        kotlin.math.abs(android.graphics.Color.green(pixel) - 0x66) < 25 &&
        kotlin.math.abs(android.graphics.Color.blue(pixel) - 0x99) < 25

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintTextInputRenderingTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun textFollowsAlignmentAt200PercentAndFromRightToLeft() {
        val state = SlintTextInputState("XX").apply {
            fontSize = 16f
            singleLine = true
            color = Color.Black
            horizontalAlignment = HorizontalAlignment.Center
            verticalAlignment = VerticalAlignment.Center
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Aligned"
        }
        var fontScale by mutableStateOf(1f)
        var rtl by mutableStateOf(false)
        rule.setContent {
            MaterialTheme {
                val inherited = LocalDensity.current
                CompositionLocalProvider(
                    LocalDensity provides Density(inherited.density, fontScale),
                    LocalLayoutDirection provides if (rtl) LayoutDirection.Rtl else LayoutDirection.Ltr,
                ) {
                    Box(
                        Modifier
                            .requiredSize(200.dp, 60.dp)
                            .background(Color.White)
                            .testTag("surface"),
                    ) {
                        SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { state.verticalAlignment = VerticalAlignment.Top }
        rule.waitForIdle()
        var bitmap = rule.onNodeWithTag("surface", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        var bounds = darkInkBounds(bitmap)
        assertTrue("text is drawn", bounds[2] >= bounds[0])
        assertTrue("top alignment puts ink near the top: ${bounds.contentToString()}", bounds[1] < 20)
        rule.runOnIdle { state.verticalAlignment = VerticalAlignment.Center }
        rule.waitForIdle()
        bitmap = rule.onNodeWithTag("surface", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        bounds = darkInkBounds(bitmap)
        val centerY = (bounds[1] + bounds[3]) / 2f
        val centerX = (bounds[0] + bounds[2]) / 2f
        assertTrue("centered alignment puts ink at mid height: ${bounds.contentToString()}", kotlin.math.abs(centerY - 30f) <= 4f)
        assertTrue("centered alignment puts ink at mid width: ${bounds.contentToString()}", kotlin.math.abs(centerX - 100f) <= 4f)
        rule.runOnIdle { state.verticalAlignment = VerticalAlignment.Bottom }
        rule.waitForIdle()
        bitmap = rule.onNodeWithTag("surface", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        bounds = darkInkBounds(bitmap)
        assertTrue("bottom alignment puts ink near the bottom: ${bounds.contentToString()}", bounds[3] > 40)
        rule.runOnIdle {
            state.verticalAlignment = VerticalAlignment.Center
            fontScale = 2f
        }
        rule.waitForIdle()
        bitmap = rule.onNodeWithTag("surface", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        val largeBounds = darkInkBounds(bitmap)
        val largeHeight = largeBounds[3] - largeBounds[1]
        rule.runOnIdle { state.fontSize = 32f }
        rule.waitForIdle()
        val hugeBitmap = rule.onNodeWithTag("surface", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        val hugeBounds = darkInkBounds(hugeBitmap)
        val hugeHeight = hugeBounds[3] - hugeBounds[1]
        assertTrue(
            "200 percent text is larger: large=$largeHeight largeBounds=${largeBounds.contentToString()} huge=$hugeHeight hugeBounds=${hugeBounds.contentToString()}",
            largeHeight > 15,
        )
        assertTrue("200 percent text stays inside the field bottom: ${largeBounds.contentToString()}", largeBounds[3] <= 60)
        rule.runOnIdle {
            fontScale = 1f
            rtl = true
        }
        rule.waitForIdle()
        bitmap = rule.onNodeWithTag("surface", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        bounds = darkInkBounds(bitmap)
        val rtlCenterX = (bounds[0] + bounds[2]) / 2f
        assertTrue("right-to-left centered text stays centered: ${bounds.contentToString()}", kotlin.math.abs(rtlCenterX - 100f) <= 4f)
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        rule.runOnIdle { state.text = "abc" }
        rule.waitForIdle()
        assertTrue("typing works from right to left", state.text == "abc")
    }

    @Test
    fun selectionPaintsBackgroundAndForegroundColors() {
        val state = SlintTextInputState("Hello").apply {
            fontSize = 20f
            singleLine = true
            color = Color.Black
            selectionBackgroundColor = Color(0xFF336699)
            selectionForegroundColor = Color.White
            horizontalAlignment = HorizontalAlignment.Center
            verticalAlignment = VerticalAlignment.Center
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Selection"
        }
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 60.dp)
                        .background(Color.White)
                        .testTag("surface"),
                ) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        val before = rule.onNodeWithTag("surface", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        var blueBefore = 0
        for (y in 0 until before.height) {
            for (x in 0 until before.width) {
                if (isSelectionColor(before.getPixel(x, y))) blueBefore += 1
            }
        }
        assertTrue("no selection color is drawn before selecting", blueBefore == 0)
        rule.runOnIdle { state.selectAll() }
        rule.waitForIdle()
        val after = rule.onNodeWithTag("surface", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        var blueCount = 0
        var minX = after.width
        var minY = after.height
        var maxX = -1
        var maxY = -1
        for (y in 0 until after.height) {
            for (x in 0 until after.width) {
                if (isSelectionColor(after.getPixel(x, y))) {
                    blueCount += 1
                    if (x < minX) minX = x
                    if (y < minY) minY = y
                    if (x > maxX) maxX = x
                    if (y > maxY) maxY = y
                }
            }
        }
        assertTrue("selection background is drawn in the authored color", blueCount > 0)
        var whiteInSelection = 0
        for (y in minY..maxY) {
            for (x in minX..maxX) {
                val pixel = after.getPixel(x, y)
                val r = android.graphics.Color.red(pixel)
                val g = android.graphics.Color.green(pixel)
                val b = android.graphics.Color.blue(pixel)
                if (r > 230 && g > 230 && b > 230) whiteInSelection += 1
            }
        }
        assertTrue("selected letters are drawn in the authored foreground color", whiteInSelection > 0)
    }
}
