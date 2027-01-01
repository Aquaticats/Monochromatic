// What: draws the player's generated SettingsPage and checks the Templates heading and first template row.
// Why: a listener sees the heading above two 72 dp template rows, so the list must not scroll past the heading.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.background` paints the page canvas under the generated screen.
// Why: the bench draws the page on the window's canvas in the same layout box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` give the screen the bench size.
// Why: the page fills a 411 by 891 logical pixel window as the conformance bench draws it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation-layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme`, `LocalTextStyle` and `TextStyle` supply the bench's Material defaults and font style.
// Why: the conformance bench draws the generated screen with Roboto Flex and animated text advances.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
// What: `CompositionLocalProvider` and `LocalDensity` fix the density to the bench's logical pixel scale.
// Why: the player's sizes are in logical pixels and sp stays unscaled.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextMotion
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
// What: the generated SettingsPage, its invented template rows and the host font hook.
// Why: the test draws the exact Kotlin the generator wrote from the player's files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SettingsPage, SettingsPageState, S_SettingsTemplateRow } from './player';
// ```
import dev.monochromatic.composeslints.player.S_SettingsTemplateRow
import dev.monochromatic.composeslints.player.SettingsPage
import dev.monochromatic.composeslints.player.SettingsPageState
import dev.monochromatic.composeslints.player.Theme
import dev.monochromatic.composeslints.player.support.LocalSlintFontHost
import dev.monochromatic.composeslints.player.support.SlintFontHost
// What: JUnit and Robolectric draw the generated screen on the host JVM with real Compose.
// Why: the checks read the drawn bounds a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, true, Rule, Test, RunWith } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `GeneratedSettingsPageTest` checks the first heading and first template row of Settings stand open.
// Why: a focused list taller than the viewport made Compose scroll the page down and hide both.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class GeneratedSettingsPageTest {
    // What: `rule` hosts the generated page in an empty activity.
    // Why: the rule draws it in two frames as the conformance bench does and exposes each tagged element's bounds.
    @get:Rule
    val rule = createComposeRule()

    // What: `logicalBounds` converts one drawn node's bounds to logical pixels.
    // Why: Slint's sizes are logical pixels and the test display density is one.
    private fun logicalBounds(node: SemanticsNode): FloatArray {
        val density = rule.density.density
        val bounds = node.boundsInRoot
        return floatArrayOf(
            bounds.left / density,
            bounds.top / density,
            bounds.width / density,
            bounds.height / density,
        )
    }

    // What: `benchRobotoFlex` builds the bench's Roboto Flex family for one request's axes.
    // Why: the conformance bench draws the player texts with the same font and variation axes.
    private fun benchRobotoFlex(axes: List<Pair<String, Float>>): FontFamily {
        val file = File(
            System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"),
            "package/font/roboto-flex/android-res/font/roboto_flex.ttf",
        )
        val weights = listOf(FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold)
        return FontFamily(
            weights.map { weight ->
                val settings = ArrayList<FontVariation.Setting>()
                if (axes.none { axis -> axis.first.equals("wght", ignoreCase = true) }) {
                    settings.add(FontVariation.weight(weight.weight))
                }
                for (axis in axes) {
                    when (axis.first.lowercase()) {
                        "opsz" -> settings.add(FontVariation.Setting("opsz", axis.second))
                        "grad" -> settings.add(FontVariation.grade(axis.second.toInt()))
                        "wght" -> settings.add(FontVariation.weight(axis.second.toInt()))
                        else -> settings.add(FontVariation.Setting(axis.first, axis.second))
                    }
                }
                Font(
                    file = file,
                    weight = weight,
                    style = FontStyle.Normal,
                    variationSettings = FontVariation.Settings(*settings.toTypedArray()),
                )
            },
        )
    }

    // What: `templatesHeadingAndFirstRowStandWhereSlintPlacesThem` draws SettingsPage and reads both boxes.
    // Why: Slint draws a 44 dp heading above two 72 dp rows 2 dp apart at y 64, 108 and 182.
    @Test
    fun templatesHeadingAndFirstRowStandWhereSlintPlacesThem() {
        val state = SettingsPageState().apply {
            rows.set(
                listOf(
                    S_SettingsTemplateRow(label = "Track rows", line = "3:20 −1.0 dBTP", icon = "queue_music"),
                    S_SettingsTemplateRow(label = "Playing track", line = "1 of 4 −1.0 dBTP", icon = "play_circle"),
                ),
            )
            autoPlayEnabled.set(false)
            autoPlayText.set("Select first, then Play")
            textSizeSummary.set("20, 20, 14, 14")
            textSizeSpoken.set("Pane titles 20, group heading letters 20, folder names 14, track titles 14")
            memorySummary.set("Automatic")
            appVolumePercent.set(80)
            volumeText.set("80%")
        }
        Theme.schemeOverride.set(1)
        val fontFamily = benchRobotoFlex(listOf("opsz" to 14f, "GRAD" to 0f))
        val current = mutableStateOf(false)
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    if (current.value) {
                        val density = LocalDensity.current
                        CompositionLocalProvider(
                            LocalDensity provides Density(density.density, 1f),
                            LocalSlintFontHost provides SlintFontHost { request ->
                                benchRobotoFlex(request.axes.map { it.tag to it.value })
                            },
                        ) {
                            Box(Modifier.requiredSize(411.dp, 891.dp).testTag("bench-root")) {
                                Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
                                    SettingsPage(state)
                                }
                            }
                        }
                    } else {
                        Box(Modifier.fillMaxSize().testTag("__empty__"))
                    }
                }
            }
        }
        rule.runOnIdle { current.value = true }
        rule.waitForIdle()
        val heading = logicalBounds(rule.onNodeWithTag("templates-heading", useUnmergedTree = true).fetchSemanticsNode())
        val rows = rule.onAllNodesWithTag("row-box", useUnmergedTree = true)
        val first = logicalBounds(rows[0].fetchSemanticsNode())
        val second = logicalBounds(rows[1].fetchSemanticsNode())
        assertEquals("heading x", 0.0, heading[0].toDouble(), 1.5)
        assertEquals("heading y", 64.0, heading[1].toDouble(), 1.5)
        assertEquals("heading width", 411.0, heading[2].toDouble(), 1.5)
        assertEquals("heading height", 44.0, heading[3].toDouble(), 1.5)
        assertEquals("first row x", 16.0, first[0].toDouble(), 1.5)
        assertEquals("first row y", 108.0, first[1].toDouble(), 1.5)
        assertEquals("first row width", 379.0, first[2].toDouble(), 1.5)
        assertEquals("first row height", 72.0, first[3].toDouble(), 1.5)
        assertEquals("second row y", 182.0, second[1].toDouble(), 1.5)
        assertEquals("second row height", 72.0, second[3].toDouble(), 1.5)
        // The row with the auto-play switch is as high as its two lines of text, as Slint draws it.
        val switchRow = logicalBounds(rule.onNodeWithTag("switch-row", useUnmergedTree = true).fetchSemanticsNode())
        assertEquals("switch row y", 298.0, switchRow[1].toDouble(), 1.5)
        assertEquals("switch row height", 72.0, switchRow[3].toDouble(), 1.5)
        // The scroll bar starts under the 64 dp header and spans the 827 dp list viewport, as Slint draws it.
        val scrollBar = logicalBounds(rule.onNodeWithTag("zone-touch", useUnmergedTree = true).fetchSemanticsNode())
        assertEquals("scroll bar y", 64.0, scrollBar[1].toDouble(), 1.5)
        assertEquals("scroll bar height", 827.0, scrollBar[3].toDouble(), 1.5)
    }
}
