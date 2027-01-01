// What: draws the player's generated SettingsPage and checks the Templates heading and first template row.
// Why: a listener sees the heading above two 72 px template rows, so neither may collapse to nothing.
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
import androidx.compose.runtime.SideEffect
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
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `GeneratedSettingsPageTest` checks the first heading and first template row of Settings stand open.
// Why: the page loses both and shifts its sections up when their layout info collapses.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class GeneratedSettingsPageTest {
    // What: `rule` hosts the generated page in an empty activity.
    // Why: the rule draws it and exposes each tagged element's drawn bounds.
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

    // What: `templatesHeadingAndFirstRowKeepTheirSlintSizes` draws SettingsPage and reads both drawn boxes.
    // Why: a listener sees a 44 dp Templates heading and two 72 dp template rows 2 dp apart.
    @Test
    fun templatesHeadingAndFirstRowKeepTheirSlintSizes() {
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
                                SideEffect {
                                    val firstRow = state.scope_SettingsPage_templateFoldRows.instances().firstOrNull()
                                    println("SETTINGS_COMPOSE_FRAME assigned=${state.assignedWidth}/${state.assignedHeight} heading=${state.templatesHeading.infoV(state.assignedWidth)} headingWr=${state.rowClearOfLyingFold.infoV(state.assignedWidth)} body=${state.body.infoV(state.assignedWidth)} contentHeight=${state.bodyFlick.contentHeight.value} firstRow=${firstRow?.infoV(379f)} firstH=${firstRow?.rowBox?.height?.value} placed=${firstRow?.placedTop?.value} shift=${firstRow?.shift?.value}")
                                }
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
        println("SETTINGS_STATE assigned=${state.assignedWidth}/${state.assignedHeight} headingInfo=${state.templatesHeading.infoV(411f)} heading0=${state.templatesHeading.infoV(0f)} headingCells=${state.templatesHeading.cells().size} headingPad=${state.templatesHeading.paddingTop.value}/${state.templatesHeading.paddingBottom.value} text=${state.text.text.value} metrics=${state.text.metrics != null} fam=${state.text.resolvedFontFamily != null}")
        println("SETTINGS_BODY body=${state.body.infoV(411f)} body0=${state.body.infoV(0f)} contentHeight=${state.bodyFlick.contentHeight.value} templatePad=${state.templatesPad.infoV(411f)} templatePad0=${state.templatesPad.infoV(0f)} rowHeight=${state.rowHeight.value} theme=${Theme.labelLarge.value}/${Theme.labelLargeLine.value}/${Theme.bodyLargeLine.value}/${Theme.bodyMediumLine.value}")
        val rowStates = state.scope_SettingsPage_templateFoldRows.instances()
        for ((rowIndex, rowState) in rowStates.withIndex()) {
            val box = rowState.rowBox
            println("SETTINGS_ROWSTATE $rowIndex info=${rowState.infoV(379f)} info0=${rowState.infoV(0f)} boxHeight=${box.height.value} least=${box.leastHeight.value} assigned=${box.assignedWidth} content=${box.rowContent.intrinsicInfoV(box.assignedWidth)} content0=${box.rowContent.intrinsicInfoV(0f)} title=${box.rowTitle.text.value} titleHeight=${box.rowTitle.infoV(295f)} shift=${rowState.shift.value} textTop=${rowState.textTop.value} textHeight=${rowState.textHeight.value} placedTop=${rowState.placedTop.value}")
        }
        rule.mainClock.advanceTimeByFrame()
        rule.waitForIdle()
        println("SETTINGS_AFTER_FRAME contentHeight=${state.bodyFlick.contentHeight.value} heading=${logicalBounds(rule.onNodeWithTag("templates-heading", useUnmergedTree = true).fetchSemanticsNode()).joinToString()}")
        rule.runOnIdle { state.templatesHeading.paddingTop.set(17f) }
        rule.waitForIdle()
        println("SETTINGS_PAD17 heading=${logicalBounds(rule.onNodeWithTag("templates-heading", useUnmergedTree = true).fetchSemanticsNode()).joinToString()} rowsFirst=${logicalBounds(rule.onAllNodesWithTag("row-box", useUnmergedTree = true)[0].fetchSemanticsNode()).joinToString()}")
        rule.runOnIdle { state.templatesHeading.paddingTop.set(16f) }
        rule.waitForIdle()
        println("SETTINGS_PAD16 heading=${logicalBounds(rule.onNodeWithTag("templates-heading", useUnmergedTree = true).fetchSemanticsNode()).joinToString()} rowsFirst=${logicalBounds(rule.onAllNodesWithTag("row-box", useUnmergedTree = true)[0].fetchSemanticsNode()).joinToString()}")
        val heading = logicalBounds(rule.onNodeWithTag("templates-heading", useUnmergedTree = true).fetchSemanticsNode())
        println("SETTINGS_HEADING ${heading.joinToString()}")
        val rows = rule.onAllNodesWithTag("row-box", useUnmergedTree = true)
        val first = logicalBounds(rows[0].fetchSemanticsNode())
        val second = logicalBounds(rows[1].fetchSemanticsNode())
        println("SETTINGS_ROWS first=${first.joinToString()} second=${second.joinToString()}")
        assertTrue("Templates heading height was ${heading[3]}", heading[3] >= 43f)
        assertTrue("first template row height was ${first[3]}", kotlin.math.abs(first[3] - 72f) <= 1.5f)
        assertEquals("first row top", (heading[1] + heading[3]).toDouble(), first[1].toDouble(), 1.5)
        assertEquals("second row top", (first[1] + first[3] + 2f).toDouble(), second[1].toDouble(), 1.5)
    }
}
