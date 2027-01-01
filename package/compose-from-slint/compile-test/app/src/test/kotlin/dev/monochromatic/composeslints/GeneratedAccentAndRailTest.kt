// What: what the host accent answer and the animated Flickable offset draw and speak on the generated screens.
// Why: a listener meets the accent colour the device reports, its transparent fallback and the rail gliding to its
// new offset, at default, double-text and right-to-left settings.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.layout.Box`, `background` and `requiredSize` draw the measured probe root.
// Why: pixel probes read a known box around the generated screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, background, requiredSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme` gives the generated screens their Material defaults.
// Why: the generated windows draw inside the same theme the app supplies.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `CompositionLocalProvider`, `getValue`, `mutableStateOf` and `setValue` supply changing device answers.
// Why: the accent answer changes while one screen is composed, and the 200 percent and RTL variants reuse the rule.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider, mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `Color`, `asAndroidBitmap` and `LocalDensity`/`LocalLayoutDirection` build and read the test device.
// Why: the accent is drawn as a colour and the last case doubles text and mirrors the reading direction.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color, asAndroidBitmap, LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
// What: `Density` and `LayoutDirection` set the double-text and right-to-left device answers.
// Why: the shared screen must still hold when the system text is doubled and the language reads right to left.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
// What: the generated accent probe and the animated rail screens and their states.
// Why: the test draws the exact Kotlin the generator wrote from the two examples.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AccentColorProbe, AccentColorProbeState, AnimatedRailFlickable, AnimatedRailFlickableState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.AccentColorProbe
import dev.monochromatic.composeslints.screens.AccentColorProbeState
import dev.monochromatic.composeslints.screens.AnimatedRailFlickable
import dev.monochromatic.composeslints.screens.AnimatedRailFlickableState
// What: the generated support host answer context.
// Why: the test supplies the accent answer the app hands to a shared screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HostAnswers, LocalSlintContext, SlintContext } from './screens/support';
// ```
import dev.monochromatic.composeslints.screens.support.HostAnswers
import dev.monochromatic.composeslints.screens.support.LocalSlintContext
import dev.monochromatic.composeslints.screens.support.SlintContext
// What: `File` and `JSONObject` read Slint's measured places and values.
// Why: every expected number comes from drawing the same example with Slint, not from a copy in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// ```
import java.io.File
import org.json.JSONObject
// What: JUnit and Robolectric draw the generated screens on the host JVM with real Compose.
// Why: the probes are real drawn pixels, bounds and semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `repositoryRoot()` reads the checkout path Gradle passes.
// Why: Slint's measurement file lives in the checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// function repositoryRoot(): string { return process.env.COMPOSE_FROM_SLINT_REPO_ROOT; }
// ```
private fun accentRepositoryRoot(): File =
    File(System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"))

// What: `accentRailMeasurements()` loads the committed Slint measurement file.
// Why: the test compares with Slint's own drawn bounds and clock values.
//
// In TS you'd write (pseudocode):
// ```ts
// function accentRailMeasurements(): Record<string, unknown> { return JSON.parse(readFileSync(...)); }
// ```
private fun accentRailMeasurements(): JSONObject =
    JSONObject(
        File(
            accentRepositoryRoot(),
            "package/compose-from-slint/compose-support/fixtures/slint_accent_and_rail_measurements.json",
        ).readText(),
    )

// What: `colorFromHex(text)` parses Slint's `#rrggbbaa` colour text.
// Why: Slint's measured testable colour snapshot names the host accent in its own spelling.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorFromHex(text: string): Color { return Color(parseInt(text.slice(1), 16)); }
// ```
private fun colorFromHex(text: String): Color {
    val hex = text.removePrefix("#").toLong(16)
    return Color(
        red = ((hex shr 24) and 0xFF).toInt() / 255f,
        green = ((hex shr 16) and 0xFF).toInt() / 255f,
        blue = ((hex shr 8) and 0xFF).toInt() / 255f,
        alpha = (hex and 0xFF).toInt() / 255f,
    )
}

// What: `assertLogicalBounds` compares one node's place and size with Slint's numbers.
// Why: the same window drawn by both sides must put the swatch and rail where Slint puts them.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertLogicalBounds(node, x, y, width, height, name, tolerance): void { ... }
// ```
private fun assertLogicalBounds(
    bounds: androidx.compose.ui.geometry.Rect,
    density: Float,
    x: Float,
    y: Float,
    width: Float,
    height: Float,
    name: String,
    tolerance: Float = 1.5f,
) {
    val actual = "x=${bounds.left / density} y=${bounds.top / density} width=${bounds.width / density} height=${bounds.height / density}"
    assertEquals("$name x ($actual)", x.toDouble(), (bounds.left / density).toDouble(), tolerance.toDouble())
    assertEquals("$name y ($actual)", y.toDouble(), (bounds.top / density).toDouble(), tolerance.toDouble())
    assertEquals("$name width ($actual)", width.toDouble(), (bounds.width / density).toDouble(), tolerance.toDouble())
    assertEquals("$name height ($actual)", height.toDouble(), (bounds.height / density).toDouble(), tolerance.toDouble())
}

// What: `GeneratedAccentAndRailTest` draws the accent probe and the animated rail examples under Robolectric.
// Why: the host accent must reach the drawn colour and follow a change, and the animated offset must move as Slint's does.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedAccentAndRailTest {
    // What: `rule` hosts one generated screen per case in an empty activity.
    // Why: the rule draws the screens and drives their real clicks and frame clock.
    @get:Rule
    val rule = createComposeRule()

    // What: `accentFollowsTheHostAnswerAndItsFallback` changes the host accent while the screen stays composed.
    // Why: D108 and the shared screen ask the device for its accent, transparent means none, and a change repaints.
    @Test
    fun accentFollowsTheHostAnswerAndItsFallback() {
        val fixtures = accentRailMeasurements().getJSONObject("accent_color.slint")
        val width = fixtures.getDouble("width").toFloat()
        val height = fixtures.getDouble("height").toFloat()
        val swatchJs = fixtures.getJSONObject("elements").getJSONObject("swatch")
        val lineJs = fixtures.getJSONObject("elements").getJSONObject("line")
        val hostMeasured = colorFromHex(
            fixtures.getJSONObject("snapshots").getJSONObject("host_accent").getString("accent-source"),
        )
        val overrideMeasured = colorFromHex(
            fixtures.getJSONObject("snapshots").getJSONObject("override").getString("accent-source"),
        )
        val hostAccent = mutableStateOf(Color.Transparent)
        val host = object : HostAnswers {
            override val accentColor: Color get() = hostAccent.value
        }
        val state = AccentColorProbeState()
        rule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(host)) {
                MaterialTheme {
                    Box(Modifier.requiredSize(width.dp, height.dp).testTag("probe-root")) {
                        AccentColorProbe(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        // Without a host accent the source is transparent and the baseline words draw.
        assertEquals(Color.Transparent, state.accentSource.value)
        rule.onNodeWithText("Baseline").assertExists()
        rule.onNodeWithContentDescription("No accent").assertExists()
        val density = rule.density.density
        assertLogicalBounds(
            rule.onNodeWithTag("swatch", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot,
            density,
            swatchJs.getDouble("x").toFloat(),
            swatchJs.getDouble("y").toFloat(),
            swatchJs.getDouble("width").toFloat(),
            swatchJs.getDouble("height").toFloat(),
            "swatch no accent",
        )
        val lineBounds = rule.onNodeWithTag("line", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertEquals("line no accent x", lineJs.getDouble("x").toFloat().toDouble(), (lineBounds.left / density).toDouble(), 2.5)
        assertEquals("line no accent y", lineJs.getDouble("y").toFloat().toDouble(), (lineBounds.top / density).toDouble(), 2.5)
        // A host accent reaches the source, the words and the drawn swatch pixel.
        rule.runOnIdle { hostAccent.value = hostMeasured }
        rule.waitForIdle()
        assertEquals(hostMeasured, state.accentSource.value)
        rule.onNodeWithText("Host accent").assertExists()
        rule.onNodeWithContentDescription("Host accent").assertExists()
        val swatchBounds = rule.onNodeWithTag("swatch", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        var picture = rule.onNodeWithTag("probe-root", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        assertEquals(
            "swatch pixel with host accent",
            android.graphics.Color.rgb(0x60, 0x60, 0xC0),
            picture.getPixel(
                (swatchBounds.left + swatchBounds.width / 2f).toInt(),
                (swatchBounds.top + swatchBounds.height / 2f).toInt(),
            ),
        )
        // A changed host accent repaints the same screen without a new window.
        rule.runOnIdle { hostAccent.value = Color(0xFFAA3377) }
        rule.waitForIdle()
        assertEquals(Color(0xFFAA3377), state.accentSource.value)
        picture = rule.onNodeWithTag("probe-root", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        assertEquals(
            "swatch pixel after host change",
            android.graphics.Color.rgb(0xAA, 0x33, 0x77),
            picture.getPixel(
                (swatchBounds.left + swatchBounds.width / 2f).toInt(),
                (swatchBounds.top + swatchBounds.height / 2f).toInt(),
            ),
        )
        // An opaque override wins, and transparent follows the host again.
        rule.runOnIdle { state.accentOverride.set(overrideMeasured) }
        rule.waitForIdle()
        assertEquals(overrideMeasured, state.accentSource.value)
        rule.runOnIdle { state.accentOverride.set(Color.Transparent) }
        rule.waitForIdle()
        assertEquals(Color(0xFFAA3377), state.accentSource.value)
    }

    // What: `accentHoldsAtDoubleTextAndRightToLeft` draws the same probe on a mirrored large-text device.
    // Why: a listener with a right-to-left language and 200 percent text still hears and sees the accent.
    @Test
    fun accentHoldsAtDoubleTextAndRightToLeft() {
        val hostAccent = mutableStateOf(Color(0xFF336699))
        val host = object : HostAnswers {
            override val accentColor: Color get() = hostAccent.value
        }
        val state = AccentColorProbeState()
        rule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, 2f),
                LocalLayoutDirection provides LayoutDirection.Rtl,
                LocalSlintContext provides SlintContext(host),
            ) {
                MaterialTheme {
                    Box(Modifier.requiredSize(240.dp, 88.dp).testTag("probe-root")) {
                        AccentColorProbe(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithText("Host accent").assertExists()
        rule.onNodeWithContentDescription("Host accent").assertExists()
        val density = rule.density.density
        val swatch = rule.onNodeWithTag("swatch", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The horizontal row mirrors once: the 48 wide swatch sits 8 px from the right edge of 240.
        assertEquals("swatch right-to-left x", 240.0 - 8.0 - 48.0, (swatch.left / density).toDouble(), 1.5)
    }

    // What: `railAnimatesAnUnboundContentYToSlintsTimes` clicks the rail and checks the offset at Slint's times.
    // Why: `animate content-y` without a written binding animates assignments to the live offset as Slint does.
    @Test
    fun railAnimatesAnUnboundContentYToSlintsTimes() {
        val fixtures = accentRailMeasurements().getJSONObject("flickable_animated_content_y.slint")
        val firstJs = fixtures.getJSONObject("elements").getJSONObject("first")
        val times = fixtures.getString("times").split(',').map { it.toInt() }
        val offsets = fixtures.getString("offsets").split(',').map { it.toFloat() }
        val state = AnimatedRailFlickableState()
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(200.dp, 120.dp).testTag("rail-root")) {
                    AnimatedRailFlickable(state)
                }
            }
        }
        rule.waitForIdle()
        assertEquals(0f, state.offset.value, 0.01f)
        val densityPx = rule.density.density
        assertLogicalBounds(
            rule.onNodeWithTag("first", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot,
            densityPx,
            firstJs.getDouble("x").toFloat(),
            firstJs.getDouble("y").toFloat(),
            firstJs.getDouble("width").toFloat(),
            firstJs.getDouble("height").toFloat(),
            "first row before the jump",
        )
        rule.onNodeWithContentDescription("Harbour").assertExists()
        rule.onNodeWithContentDescription("Jump the rail").performClick()
        rule.waitForIdle()
        assertEquals("jumps after the click", 1, state.jumps.value)
        var current = 0
        for (index in times.indices) {
            if (times[index] > current) {
                rule.mainClock.advanceTimeBy((times[index] - current).toLong(), ignoreFrameDuration = true)
                current = times[index]
                rule.waitForIdle()
            }
            assertEquals(
                "rail offset at ${times[index]}ms",
                offsets[index].toDouble(),
                state.offset.value.toDouble(),
                0.75,
            )
        }
        // Let Compose apply the moved scroll state in one more frame before reading the drawn picture.
        rule.mainClock.advanceTimeBy(16, ignoreFrameDuration = true)
        rule.waitForIdle()
        // The first row moved up by 24 px, so logical y 30 now shows the second row's colour and y 10 still the first.
        val picture = rule.onNodeWithTag("rail-root", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        assertEquals(
            "second row under the top edge",
            android.graphics.Color.rgb(0x77, 0x99, 0xBB),
            picture.getPixel((10f * densityPx).toInt(), (30f * densityPx).toInt()),
        )
        assertEquals(
            "first row at the top edge",
            android.graphics.Color.rgb(0x33, 0x55, 0x99),
            picture.getPixel((10f * densityPx).toInt(), (10f * densityPx).toInt()),
        )
        rule.onNodeWithText("Rail moved").assertExists()
    }

    // What: `railJumpsAtOnceWithReducedMotion` checks the same click under the less-motion answer.
    // Why: an animation disabled by the system setting shows the target at once.
    @Test
    fun railJumpsAtOnceWithReducedMotion() {
        val state = AnimatedRailFlickableState()
        rule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(object : HostAnswers {
                    override val reducedMotion: Boolean get() = true
                }),
            ) {
                MaterialTheme {
                    AnimatedRailFlickable(state)
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Jump the rail").performClick()
        rule.waitForIdle()
        assertEquals("jumps under reduced motion", 1, state.jumps.value)
        assertEquals(-24f, state.offset.value, 0.75f)
    }
}
