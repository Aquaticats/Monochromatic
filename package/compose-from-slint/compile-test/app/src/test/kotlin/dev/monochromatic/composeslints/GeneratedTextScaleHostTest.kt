// Checks that the generated player screens grow with the system's text size: a line height and a row height from the
// generated Sp table grow, and no letter is enlarged twice, when a host supplies Android's text curve.

// What:     `package dev.monochromatic.composeslints` places this test beside the other generated-screen checks.
// Why:      the compiled player screens live in `dev.monochromatic.composeslints.player`.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.composeslints

// What:     `import android.content.res.Configuration` builds a context whose resources carry one system text scale.
// Why:      Android's own text curve turns sp into dp through the context's font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Configuration } from 'android/content/res';
// ```
import android.content.res.Configuration

// What:     `import androidx.compose.foundation.layout.Box` and `requiredSize` give the screen a phone window.
// Why:      the generated Settings page fills its parent at the bench's 411 by 891 logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize

// What:     `import androidx.compose.material3.MaterialTheme`, `LocalTextStyle` and `TextStyle` set the app's text defaults.
// Why:      the generated screens run under Material defaults with Roboto Flex and animated text advances.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the outer density and the font host.
// Why:      the test changes the density around the standing screen as a system text-size change does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.platform.LocalDensity` reads the test display's pixel density.
// Why:      the logical pixel sizes and the context-built density share that pixel density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.semantics.SemanticsActions` reads a drawn text's layout result.
// Why:      the test checks the drawn font size and density of a heading a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText

// What:     `import androidx.compose.ui.text.TextStyle` and its font types set the bench's text defaults.
// Why:      the generated headings draw with Roboto Flex through the test's text style and host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle, FontFamily, FontWeight, FontStyle, FontVariation, TextMotion } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextMotion

// What:     `import androidx.compose.ui.unit.Density`, `TextUnit`, `dp` and `sp` build the device text settings.
// Why:      the test compares Android's text-curve sizes with what the screen drew.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, TextUnit, dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// What:     `java.io.File` reads Roboto Flex from the checkout.
// Why:      the generated text's optical size and widths need the same font the bench draws with.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// ```
import java.io.File

// What:     the generated player Settings page, its state, row struct, Sp table, Theme global and text-scale host.
// Why:      the test draws the exact Kotlin the generator wrote from the player's Slint files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { S_SettingsTemplateRow, SettingsPage, SettingsPageState, Sp, Theme, LocalSlintFontHost, SlintFontHost, SlintTextScaleArea, slintSpAt } from './player';
// ```
import dev.monochromatic.composeslints.player.S_SettingsTemplateRow
import dev.monochromatic.composeslints.player.SettingsPage
import dev.monochromatic.composeslints.player.SettingsPageState
import dev.monochromatic.composeslints.player.Sp
import dev.monochromatic.composeslints.player.Theme
import dev.monochromatic.composeslints.player.support.LocalSlintFontHost
import dev.monochromatic.composeslints.player.support.SlintFontHost
import dev.monochromatic.composeslints.player.support.SlintTextScaleArea
import dev.monochromatic.composeslints.player.support.slintSpAt

// What: `import org.junit.After` marks a function the test runner calls after every test of the class.
// Why: the generated globals are shared by all test classes, so this class puts back what it changed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach } from 'vitest';
// ```
import org.junit.After

// What: JUnit and Robolectric draw the generated screen on the host JVM with real Compose.
// Why: the checks read the real drawn bounds and text styles a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Whole-pixel rounding allowance in logical pixels. */
private const val TOLERANCE_DP: Float = 1.5f

/** Vertical padding above and below a Settings list row's texts (`settings_list_row.slint`). */
private const val SETTINGS_ROW_VERTICAL_PADDING_DP: Float = 28f

/** Least height of a stock Settings row (`settings.slint`). */
private const val SETTINGS_ROW_LEAST_HEIGHT_DP: Float = 72f

/** Snug line ratio of the Slint Theme's body-large line (`theme.slint`). */
private const val BODY_LARGE_LINE_RATIO: Float = 3f / 2f

/** Snug line ratio of the Slint Theme's body-medium line (`theme.slint`). */
private const val BODY_MEDIUM_LINE_RATIO: Float = 10f / 7f

/** Base size of the Slint Theme's label-large heading (`theme.slint`). */
private const val LABEL_LARGE_BASE_SP: Float = 14f

/** Base size of Theme.body-large (`theme.slint`). */
private const val BODY_LARGE_BASE_SP: Float = 16f

/** Base size of Theme.body-medium (`theme.slint`). */
private const val BODY_MEDIUM_BASE_SP: Float = 14f

/** Draws the generated Settings page at 100 and 200 percent text and checks its line, row and letters. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class GeneratedTextScaleHostTest {
    /** Compose test fixture hosting the generated Settings page. */
    @get:Rule
    val rule = createComposeRule()

    /** Builds the density an Android window has at [scale] with the platform's own text curve. */
    private fun densityAt(scale: Float): Density {
        // Application context whose configuration the test copies.
        val base = RuntimeEnvironment.getApplication()
        // Configuration carrying the wanted system text scale.
        val configuration = Configuration(base.resources.configuration).apply { fontScale = scale }
        // Context whose resources carry that configuration, which is what Activity's density reads.
        val configured = base.createConfigurationContext(configuration)
        return Density(configured)
    }

    /** Returns the logical pixels Android makes of [base] sp at [density]. */
    private fun scaled(density: Density, base: Float): Float =
        with(density) { base.sp.toDp().value }

    /** Builds the bench's Roboto Flex family for one request's axes. */
    private fun benchRobotoFlex(axes: List<Pair<String, Float>>): FontFamily {
        // Roboto Flex file in the checkout.
        val file = File(
            System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"),
            "package/font/roboto-flex/android-res/font/roboto_flex.ttf",
        )
        // Weights the family carries.
        val weights = listOf(FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold)
        return FontFamily(
            weights.map { weight ->
                // Variation settings for this weight and the requested axes.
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

    /** Reads one tagged node's height in logical pixels. */
    private fun heightOf(tag: String): Float {
        // Drawn node carrying the written id.
        val node: SemanticsNode = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode()
        return node.boundsInRoot.height / rule.density.density
    }

    /** The generated text table before this test, which every test class of the process shares. */
    private val tableBefore: List<Float> = Sp.to.value

    /** The color scheme choice before this test, which every test class of the process shares. */
    private val schemeBefore: Int = Theme.schemeOverride.value

    /** Puts the shared values back, so a later test draws at the sizes it expects. */
    @After
    fun putTheSharedValuesBack() {
        Sp.to.value = tableBefore
        Theme.schemeOverride.value = schemeBefore
    }

    /**
     * Every composition reads the host's table, the first one included, so no screen is ever laid out at other sizes.
     * Compose may compose the readers once more after a change, because the table is written in the same composition.
     */
    @Test
    fun noCompositionReadsOtherSizesThanTheHosts() {
        val density = densityAt(2.0f)
        val table = slintSpAt(density, Sp.from.value)
        val read = mutableListOf<List<Float>>()
        rule.setContent {
            SlintTextScaleArea(
                density = density,
                table = table,
                applyTable = { given -> Sp.to.value = given },
            ) {
                read.add(Sp.to.value)
            }
        }
        rule.waitForIdle()
        assertEquals(setOf(table), read.toSet())
    }

    /** The table is written once for each change, and a standing area comes to rest instead of composing without end. */
    @Test
    fun theTableIsWrittenOnceForEachChange() {
        val at100 = slintSpAt(densityAt(1.0f), Sp.from.value)
        val at200 = slintSpAt(densityAt(2.0f), Sp.from.value)
        val table = mutableStateOf(at100)
        val unrelated = mutableStateOf(false)
        val written = mutableListOf<List<Float>>()
        rule.setContent {
            val description = if (unrelated.value) "after an unrelated change" else "before it"
            SlintTextScaleArea(
                density = densityAt(1.0f),
                table = table.value.toList(),
                applyTable = { given ->
                    written.add(given)
                    Sp.to.value = given
                },
            ) {
                Box(Modifier.requiredSize(Sp.to.value.first().dp).testTag(description))
            }
        }
        rule.waitForIdle()
        assertEquals(listOf(at100), written)
        unrelated.value = true
        rule.waitForIdle()
        rule.onNodeWithTag("after an unrelated change").fetchSemanticsNode()
        assertEquals(listOf(at100), written)
        table.value = at200
        rule.waitForIdle()
        assertEquals(listOf(at100, at200), written)
        assertEquals(at200, Sp.to.value)
    }

    /** Shows the generated Settings page with one short template row and checks the stated facts. */
    @Test
    fun linesRowsAndLettersFollowTheSystemTextSize() {
        // State with one short template row and the Settings text fields filled with invented words.
        val state = SettingsPageState().apply {
            rows.set(
                listOf(
                    S_SettingsTemplateRow(label = "Track rows", line = "3:20 −1.0 dBTP", icon = "queue_music"),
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
        // Scale the page starts at.
        val scale = mutableStateOf(1.0f)
        // Outer density the page composes under, replaced while it stands.
        val outer = mutableStateOf(densityAt(scale.value))
        // Family the generated headings draw with at their optical size.
        val family = benchRobotoFlex(listOf("opsz" to 14f, "GRAD" to 0f))
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = family,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    CompositionLocalProvider(
                        LocalSlintFontHost provides SlintFontHost { request ->
                            benchRobotoFlex(request.axes.map { it.tag to it.value })
                        },
                    ) {
                        SlintTextScaleArea(
                            density = outer.value,
                            table = slintSpAt(outer.value, Sp.from.value),
                            applyTable = { table -> Sp.to.value = table },
                        ) {
                            Box(Modifier.requiredSize(411.dp, 891.dp).testTag("bench-root")) {
                                Box(Modifier.requiredSize(411.dp, 891.dp)) {
                                    SettingsPage(state)
                                }
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        // Body-large line height from the generated Sp table at 100 percent.
        val largeLineAt100 = Theme.bodyLargeLine.value
        // Expected row height at 100 percent and at 200 percent, from Android's own text curve.
        val density100 = densityAt(1.0f)
        val density200 = densityAt(2.0f)
        // Row height expected at 100 percent.
        val rowHeight100 = maxOf(
            SETTINGS_ROW_LEAST_HEIGHT_DP,
            SETTINGS_ROW_VERTICAL_PADDING_DP +
                scaled(density100, BODY_LARGE_BASE_SP) * BODY_LARGE_LINE_RATIO +
                scaled(density100, BODY_MEDIUM_BASE_SP) * BODY_MEDIUM_LINE_RATIO,
        )
        // Row height expected at 200 percent.
        val rowHeight200 = maxOf(
            SETTINGS_ROW_LEAST_HEIGHT_DP,
            SETTINGS_ROW_VERTICAL_PADDING_DP +
                scaled(density200, BODY_LARGE_BASE_SP) * BODY_LARGE_LINE_RATIO +
                scaled(density200, BODY_MEDIUM_BASE_SP) * BODY_MEDIUM_LINE_RATIO,
        )
        // Failures gathered over the two scales.
        val failures = mutableListOf<String>()
        if (abs(heightOf("row-box") - rowHeight100) > TOLERANCE_DP) {
            failures.add("100 percent row height ${heightOf("row-box")} expected $rowHeight100")
        }
        // Raise the system text size while the page stands.
        rule.runOnIdle {
            scale.value = 2.0f
            outer.value = densityAt(2.0f)
        }
        rule.waitForIdle()
        // Body-large line height from the generated Sp table at 200 percent.
        val largeLineAt200 = Theme.bodyLargeLine.value
        if (!(largeLineAt200 > largeLineAt100)) {
            failures.add("body-large line did not grow: $largeLineAt100 then $largeLineAt200")
        }
        // Drawn row height at 200 percent.
        val rowHeightDrawn = heightOf("row-box")
        if (abs(rowHeightDrawn - rowHeight200) > TOLERANCE_DP) {
            failures.add("200 percent row height $rowHeightDrawn expected $rowHeight200")
        }
        // Drawn layout of the Templates heading, which is an accessible text.
        val results = ArrayList<TextLayoutResult>()
        rule.runOnIdle {
            rule.onNodeWithText("Templates", useUnmergedTree = true)
                .fetchSemanticsNode()
                .config[SemanticsActions.GetTextLayoutResult]
                .action
                ?.invoke(results)
        }
        assertEquals("heading layout results", 1, results.size)
        // Layout style of the drawn heading.
        val style = results.first().layoutInput.style
        // Density the heading was measured in.
        val textDensity = results.first().layoutInput.density
        // Drawn size of the heading in logical pixels.
        val drawnSize = with(textDensity) { style.fontSize.toDp().value }
        // Android's own size of label-large at 200 percent.
        val expectedSize = scaled(density200, LABEL_LARGE_BASE_SP)
        if (abs(drawnSize - expectedSize) > 0.5f) {
            failures.add("heading drawn size $drawnSize expected $expectedSize")
        }
        if (textDensity.fontScale != 1f) {
            failures.add("heading text was scaled again by font scale ${textDensity.fontScale}")
        }
        assertTrue(failures.joinToString("\n"), failures.isEmpty())
    }
}
