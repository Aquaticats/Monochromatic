// What:     `package ...wiring` places this Robolectric Compose test beside the other rendered app tests.
// Why:      it draws a generated screen from the desktop's `.slint` files inside the app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.foundation.background` fills a box with one colour.
// Why:      the test paints a plain backdrop so the drawn glyph's pixels can be told apart from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from "@compose/foundation";
// ```
import androidx.compose.foundation.background

// What:     `import androidx.compose.foundation.layout.Box` holds one child at a fixed place.
// Why:      the generated component fills the box it is given, so the test needs a measured parent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from "@compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.fillMaxSize` makes a child fill its parent.
// Why:      the generated QuarterMark root takes the test box's 48 dp square.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from "@compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.foundation.layout.requiredSize` fixes a box's width and height.
// Why:      the generated icon has no authored size and needs a square to draw in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { requiredSize } from "@compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.requiredSize

// What:     `import androidx.compose.foundation.layout.Row` lays two boxes side by side.
// Why:      the right-to-left case draws beside the ordinary one in one composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Row } from "@compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Row

// What:     `import androidx.compose.material3.MaterialTheme` gives Compose Material 3's default colours.
// Why:      a generated screen draws under the same theme as the app's other screens.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "@compose/material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.runtime.Composable` marks a small reader composable.
// Why:      the recomposition count needs a reader with a scope of its own beside the generated icon.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from "@compose/runtime";
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies values to a composition.
// Why:      the right-to-left and 200 percent cases set the layout direction and font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from "@compose/runtime";
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.ui.Modifier` carries a size, tag, backdrop or counting layout.
// Why:      the test attaches those to the box around the generated component.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from "@compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.graphics.Color` names the ink and backdrop colours.
// Why:      a pixel check compares the drawn colour with the colour the state was given.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from "@compose/ui/graphics";
// ```
import androidx.compose.ui.graphics.Color

// What:     `import androidx.compose.ui.graphics.SolidColor` wraps one colour as Slint's brush value.
// Why:      QuarterMark's `ink` property is a `brush`, which is a SolidColor here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from "@compose/ui/graphics";
// ```
import androidx.compose.ui.graphics.SolidColor

// What:     `import androidx.compose.ui.graphics.toPixelMap` reads captured pixels from an image.
// Why:      the test checks what the drawn glyph puts on screen.
//
// In TS you'd write (pseudocode):
// ```ts
// // image.toPixelMap() gives a two dimensional array of pixels.
// ```
import androidx.compose.ui.graphics.toPixelMap

// What:     `import androidx.compose.ui.layout.layout` wraps a node to count its measure passes.
// Why:      one state change must not measure the icon more than once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from "@compose/ui/layout";
// ```
import androidx.compose.ui.layout.layout

// What:     `import androidx.compose.ui.graphics.PixelMap` is the captured image's two-dimensional pixel array.
// Why:      the pixel count helper reads its width, height and colours.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PixelMap } from "@compose/ui/graphics";
// ```
import androidx.compose.ui.graphics.PixelMap

// What:     `import androidx.compose.ui.platform.LocalLayoutDirection` reads the composition's reading direction.
// Why:      the right-to-left case supplies `LayoutDirection.Rtl` beside the font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalLayoutDirection } from "@compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import androidx.compose.ui.unit.Density` holds pixel density and font scale together.
// Why:      the 200 percent case doubles only the font scale and keeps the screen density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density } from "@compose/ui/unit";
// ```
import androidx.compose.ui.unit.Density

// What:     `import androidx.compose.ui.platform.LocalDensity` reads the composition's pixel and font scale.
// Why:      the 200 percent case keeps the screen density and doubles only the font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from "@compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.testTag` names a node the test finds and captures.
// Why:      captureToImage takes the box around the generated icon by its tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from "@compose/ui/platform";
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.test.captureToImage` renders a node's pixels for checking.
// Why:      a listener sees a drawn folder glyph, not just a state object.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage } from "@compose/ui/test";
// ```
import androidx.compose.ui.test.captureToImage

// What:     `import androidx.compose.ui.test.hasClickAction` matches nodes a press can activate.
// Why:      the icon is decorative and takes no click action of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasClickAction } from "@compose/ui/test";
// ```
import androidx.compose.ui.test.hasClickAction

// What:     `import androidx.compose.ui.test.junit4.createComposeRule` hosts composables in a test activity.
// Why:      the cases draw the generated component with Compose's real layout and renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from "@compose/ui/test/junit4";
// ```
import androidx.compose.ui.test.junit4.createComposeRule

// What:     `import androidx.compose.ui.test.onNodeWithTag` finds the tagged box.
// Why:      the pixel capture and the measure count use that one box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag } from "@compose/ui/test";
// ```
import androidx.compose.ui.test.onNodeWithTag

// What:     `import androidx.compose.ui.unit.LayoutDirection` names left-to-right and right-to-left.
// Why:      the right-to-left case draws the same icon under `LayoutDirection.Rtl`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutDirection } from "@compose/ui/unit";
// ```
import androidx.compose.ui.unit.LayoutDirection

// What:     `import androidx.compose.ui.unit.dp` builds a device independent pixel length.
// Why:      the test box is 48 dp square, the ordinary touch target.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from "@compose/ui/unit";
// ```
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.generated.QuarterMark` is the composable the build writes.
// Why:      the test compiles and draws the exact Kotlin generated from `quarter_marks.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { QuarterMark } from "../generated/QuarterMark";
// ```
import dev.monochromatic.musicplayer.generated.QuarterMark

// What:     `import dev.monochromatic.musicplayer.generated.QuarterMarkState` holds its written properties.
// Why:      the test sets the written `name` and `ink` properties the desktop component reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { QuarterMarkState } from "../generated/QuarterMark";
// ```
import dev.monochromatic.musicplayer.generated.QuarterMarkState

// What:     `import kotlin.math.abs` measures how far a captured colour byte is from the expected one.
// Why:      the pixel check tolerates the renderer's tiny rounding of a colour channel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { abs } from "node:math";
// ```
import kotlin.math.abs

// What:     `import org.junit.Assert.assertEquals` compares expected and actual values.
// Why:      the counts and colours must equal what the case states.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertTrue` checks a condition holds.
// Why:      the glyph draws some ink pixels and leaves some backdrop showing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Rule` marks the Compose fixture field.
// Why:      JUnit runs the fixture around every test method.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Rule

// What:     `import org.junit.Test` marks one test method.
// Why:      JUnit runs each marked method.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` chooses the runner of the class.
// Why:      Robolectric supplies Android's framework and native graphics on the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { environment } from "test";
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` is that runner.
// Why:      Compose's renderer runs on the host JVM through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import "jsdom";
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.annotation.Config` sets the screen size and density qualifiers.
// Why:      the pixel test needs a known density.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment qualifiers
// ```
import org.robolectric.annotation.Config

// What:     `import org.robolectric.annotation.GraphicsMode` selects native graphics.
// Why:      `captureToImage` needs the real Skia drawing path.
//
// In TS you'd write (pseudocode):
// ```ts
// // real canvas rendering
// ```
import org.robolectric.annotation.GraphicsMode

// What:     `private const val QUARTER_MARK_TAG` names the box around the generated icon in this test.
// Why:      both pixel capture and measure counting find that one box by its tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const QUARTER_MARK_TAG = "generated-quarter-mark";
// ```
private const val QUARTER_MARK_TAG: String = "generated-quarter-mark"

// What:     `private const val MIRRORED_QUARTER_MARK_TAG` names the box drawn right to left at 200 percent text.
// Why:      the test captures that box separately from the ordinary one.
//
// In TS you'd write (pseudocode):
// ```ts
// const MIRRORED_QUARTER_MARK_TAG = "generated-quarter-mark-mirrored";
// ```
private const val MIRRORED_QUARTER_MARK_TAG: String = "generated-quarter-mark-mirrored"

// What:     `private const val MARK_TILE: Float = 60f` is the quarter box in logical pixels.
// Why:      the mark fills four fifths of its quarter box (`mark-size` in `quarter_marks.slint`),
//           so in a box of 60 it is as large as the 48 dp square of these tests.
//
// In TS you'd write (pseudocode):
// ```ts
// const MARK_TILE = 60;
// ```
private const val MARK_TILE: Float = 60f

// What:     `private fun Modifier.countingLayout(measures)` wraps a node and counts its measure passes.
// Why:      the performance case proves one state change does not measure the icon twice.
//
// In TS you'd write (pseudocode):
// ```ts
// const countingLayout = (measures: number[]) => (node) => { measures[0]++; return node.measure(); };
// ```
private fun Modifier.countingLayout(measures: IntArray): Modifier = layout { measurable, constraints ->
    // Count this measure pass of the wrapped box.
    measures[0] += 1
    // Measure the child once under the incoming constraints.
    val placeable = measurable.measure(constraints)
    // Report the child's size and place it at the origin.
    layout(placeable.width, placeable.height) { placeable.place(0, 0) }
}

// What:     `@Composable private fun NameReader(state, onRead)` reads QuarterMark's written `name` property.
// Why:      a change to `ink` must not recompose a reader that only reads `name`.
//
// In TS you'd write (pseudocode):
// ```ts
// function NameReader({ state, onRead }: { state: QuarterMarkState; onRead: () => void }) { onRead(); state.name.value; }
// ```
@Composable
private fun NameReader(
    state: QuarterMarkState,
    onRead: () -> Unit,
) {
    // Count this composition of the reader.
    onRead()
    // Read the written name so Compose subscribes only this reader to it.
    state.name.value
}

// What:     `@RunWith(...)` above `class GeneratedScreenFromSlintWiringTest` runs the class under Robolectric.
// Why:      the generated Kotlin is compiled into the app and drawn on the host renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("generated screen from Slint", () => { ... });
// ```
/** Draws the generated QuarterMark screen from the desktop `.slint` file and checks its pixels and counts. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedScreenFromSlintWiringTest {
    // What:     `@get:Rule val composeTestRule` hosts the generated screen in a test activity.
    // Why:      the cases need Compose's real layout, renderer and snapshot state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    /** Compose test fixture for drawing the generated component. */
    @get:Rule
    val composeTestRule = createComposeRule()

    // What:     `private fun drawQuarterMark(state)` draws the generated icon in a white 48 dp square.
    // Why:      the drawn picture is what a listener sees of the generated component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function drawQuarterMark(state) { rule.setContent(() => <MaterialTheme><Box ...><QuarterMark state={state} /></Box></MaterialTheme>); }
    // ```
    /** Draws the generated QuarterMark in a white 48 dp square. */
    private fun drawQuarterMark(state: QuarterMarkState) {
        composeTestRule.setContent {
            // Wrap the screen in Material 3, as the app's theme does.
            MaterialTheme {
                // Keep the screen density while optionally doubling the font scale.
                val density = LocalDensity.current
                // Supply the density and reading direction the generated screen draws under.
                CompositionLocalProvider(
                    LocalDensity provides density,
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    // The white box gives the glyph a size and a backdrop its pixels stand against.
                    Box(
                        modifier = Modifier
                            .requiredSize(48.dp)
                            .background(Color.White)
                            .testTag(QUARTER_MARK_TAG),
                    ) {
                        // Draw the generated component at the box's size.
                        QuarterMark(state, Modifier.fillMaxSize())
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    // What:     `private fun inkPixelCount(image, ink)` counts pixels drawn in the given ink colour.
    // Why:      a path covers some of the square and leaves the rest of the white backdrop visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function inkPixelCount(image, ink) { let count = 0; for (...) if (pixel === ink) count++; return count; }
    // ```
    /** Counts pixels of the captured image whose colour equals [ink]. */
    private fun inkPixelCount(
        image: PixelMap,
        ink: Color,
    ): Int {
        // Count of pixels painted in the ink colour.
        var count = 0
        // Walk every pixel the captured square holds.
        for (y in 0 until image.height) {
            for (x in 0 until image.width) {
                // Read one captured pixel.
                val pixel = image[x, y]
                // Count it when it is the opaque ink colour within a small rounding distance.
                if (pixel.alpha > 0.99f && abs(pixel.red - ink.red) < 0.01f &&
                    abs(pixel.green - ink.green) < 0.01f &&
                    abs(pixel.blue - ink.blue) < 0.01f
                ) {
                    count += 1
                }
            }
        }
        return count
    }

    // What:     `@Test fun theGeneratedGlyphDrawsItsPathAndNoClickTarget()` draws the generated icon and reads its pixels.
    // Why:      the screen is real Kotlin compiled into the app, and its drawn folder glyph must reach the screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("draws its path", () => { ... expect(ink > 0); expect(background > 0); });
    // ```
    /** Confirms the generated icon draws a folder path on screen and takes no click action. */
    @Test
    fun theGeneratedGlyphDrawsItsPathAndNoClickTarget() {
        // The generated state of QuarterMark.
        val state = QuarterMarkState()
        // Its square is as large as the box it is drawn in.
        state.tile.value = MARK_TILE
        // The folder mark is the one the round deck button shows.
        state.name.value = "folder"
        // An invented ink colour the pixel check can recognise.
        val ink = Color(0xFF123456)
        // Give the generated icon that ink colour.
        state.ink.value = SolidColor(ink)
        // Draw the generated icon in a known square.
        drawQuarterMark(state)
        // Capture what the box put on screen.
        val image = composeTestRule.onNodeWithTag(QUARTER_MARK_TAG, useUnmergedTree = true)
            .captureToImage()
            .toPixelMap()
        // Count the pixels painted in the authored ink colour.
        val inkPixels = inkPixelCount(image, ink)
        // Count the pixels still showing the white backdrop.
        val backdropPixels = inkPixelCount(image, Color.White)
        // The folder path paints ink over some of the square.
        assertTrue("the folder glyph must draw ink pixels, got $inkPixels", inkPixels > 0)
        // The folder outline leaves its inside showing the backdrop.
        assertTrue("the folder glyph must leave backdrop pixels, got $backdropPixels", backdropPixels > 0)
        // A decorative glyph takes no click action.
        assertEquals(0, composeTestRule.onAllNodes(hasClickAction()).fetchSemanticsNodes().size)
    }

    // What:     `@Test fun theGeneratedGlyphDrawsTheSameAtDoubleTextAndRightToLeft()` redraws under those settings.
    // Why:      the generated code must hold at 200 percent text and from right to left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("same at 200 percent and RTL", () => { expect(rtlImage).toEqual(ltrImage); });
    // ```
    /** Confirms the generated icon draws the same pixels from right to left and at 200 percent text. */
    @Test
    fun theGeneratedGlyphDrawsTheSameAtDoubleTextAndRightToLeft() {
        // The generated state of the ordinary drawing.
        val ordinary = QuarterMarkState()
        // Its square is as large as the box it is drawn in.
        ordinary.tile.value = MARK_TILE
        // The folder mark is the one the round deck button shows.
        ordinary.name.value = "folder"
        // An invented ink colour the pixel check can recognise.
        val ink = Color(0xFF123456)
        // Give the ordinary icon that ink colour.
        ordinary.ink.value = SolidColor(ink)
        // The generated state of the right-to-left drawing.
        val mirrored = QuarterMarkState()
        // Its square is as large as the box it is drawn in.
        mirrored.tile.value = MARK_TILE
        // The folder mark is the same written name.
        mirrored.name.value = "folder"
        // Give the mirrored icon the same ink colour.
        mirrored.ink.value = SolidColor(ink)
        // Draw both icons in one composition and capture each.
        composeTestRule.setContent {
            // Draw under the app's Material 3 theme.
            MaterialTheme {
                // Put the two boxes side by side.
                Row {
                    // The ordinary box gives the glyph a size and a backdrop.
                    Box(
                        modifier = Modifier
                            .requiredSize(48.dp)
                            .background(Color.White)
                            .testTag(QUARTER_MARK_TAG),
                    ) {
                        // Draw the ordinary left-to-right icon.
                        QuarterMark(ordinary, Modifier.fillMaxSize())
                    }
                    // The mirrored box supplies right-to-left reading at 200 percent text.
                    CompositionLocalProvider(
                        LocalDensity provides Density(LocalDensity.current.density, 2f),
                        LocalLayoutDirection provides LayoutDirection.Rtl,
                    ) {
                        // The white box gives the mirrored glyph the same square and backdrop.
                        Box(
                            modifier = Modifier
                                .requiredSize(48.dp)
                                .background(Color.White)
                                .testTag(MIRRORED_QUARTER_MARK_TAG),
                        ) {
                            // Draw the right-to-left icon at the box's size.
                            QuarterMark(mirrored, Modifier.fillMaxSize())
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // Capture the ordinary pixels.
        val ordinaryImage = composeTestRule.onNodeWithTag(QUARTER_MARK_TAG, useUnmergedTree = true)
            .captureToImage()
            .toPixelMap()
        // Capture the right-to-left pixels.
        val mirroredImage = composeTestRule.onNodeWithTag(MIRRORED_QUARTER_MARK_TAG, useUnmergedTree = true)
            .captureToImage()
            .toPixelMap()
        // Both draw the same ink and the same backdrop pixels.
        assertEquals(ordinaryImage.width, mirroredImage.width)
        assertEquals(ordinaryImage.height, mirroredImage.height)
        assertEquals(
            inkPixelCount(ordinaryImage, ink),
            inkPixelCount(mirroredImage, ink),
        )
        assertEquals(
            inkPixelCount(ordinaryImage, Color.White),
            inkPixelCount(mirroredImage, Color.White),
        )
    }

    // What:     `@Test fun changingInkKeepsTheNameReaderStillAndMeasuresOnceAtMost()` changes one property.
    // Why:      a change to ink must not recompose an unrelated reader or measure the icon twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("ink change", () => { state.ink.value = red; expect(nameReads).toBe(0); expect(measures[0]).toBeLessThanOrEqual(1); });
    // ```
    /** Confirms one ink change leaves the name reader still and measures the icon at most once. */
    @Test
    fun changingInkKeepsTheNameReaderStillAndMeasuresOnceAtMost() {
        // The generated state whose ink changes.
        val state = QuarterMarkState()
        // Its square is as large as the box it is drawn in.
        state.tile.value = MARK_TILE
        // The folder mark is the one the round deck button shows.
        state.name.value = "folder"
        // Start with one ink colour.
        state.ink.value = SolidColor(Color.Black)
        // How many times the box around the icon composed.
        var screenCompositions = 0
        // How many times the unrelated name reader composed.
        var nameReads = 0
        // How many times the box around the icon measured.
        val measures = intArrayOf(0)
        // Draw the icon with a counting box and an unrelated name reader.
        composeTestRule.setContent {
            // Draw under the app's Material 3 theme.
            MaterialTheme {
                // Wrap the icon in a white counting box.
                Box(
                    modifier = Modifier
                        .requiredSize(48.dp)
                        .background(Color.White)
                        .countingLayout(measures),
                ) {
                    // Count the wrapper's composition.
                    screenCompositions += 1
                    // Draw the generated icon.
                    QuarterMark(state, Modifier.fillMaxSize())
                }
                // Count compositions that read only the written name.
                NameReader(state) { nameReads += 1 }
            }
        }
        composeTestRule.waitForIdle()
        // Clear the counts taken by the first frame.
        screenCompositions = 0
        nameReads = 0
        measures[0] = 0
        // Change only the ink colour.
        composeTestRule.runOnIdle { state.ink.value = SolidColor(Color.Red) }
        composeTestRule.waitForIdle()
        // Report the counts for the report's measurement.
        println(
            "PERF generated quarter-mark ink screenCompositions=$screenCompositions " +
                "nameReads=$nameReads windowMeasures=${measures[0]}",
        )
        // The unrelated name reader did not compose.
        assertEquals(0, nameReads)
        // The screen wrapper did not compose.
        assertEquals(0, screenCompositions)
        // The icon was not measured twice for one change.
        assertTrue("one ink change must measure the icon at most once, got ${measures[0]}", measures[0] <= 1)
    }
}
