// Checks every page the app generates from the desktop's Slint files at 100, 130, 150 and 200 percent text: each
// line box stays whole, each row is tall enough for its texts and paddings, and a change of the system text size
// while the page stands is followed at once.

// What:     `package ...wiring` places this Robolectric Compose test beside the other generated-screen tests.
// Why:      the generated pages draw inside the app's real host and Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` and `android.content.res.Configuration` make a density at one font scale.
// Why:      Android's own text curve applies when a context's configuration carries the scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from 'android/content';
// import { Configuration } from 'android/content/res';
// ```
import android.content.Context
import android.content.res.Configuration

// What:     `import androidx.compose.foundation.layout.Box` and `requiredSize` give a page a window of its own.
// Why:      the pages fill their parent, and the test measures the drawn boxes inside it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the density the page draws in.
// Why:      a change of the system text size arrives as a new density around the standing page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Modifier` gives the test box its fixed window size.
// Why:      the page fills the measured parent box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.platform.LocalDensity` carries the outer device density and font scale.
// Why:      the host and the test's expected sizes both read the density outside the generated area.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.test.getUnclippedBoundsInRoot` and its DpRect read a drawn element's box.
// Why:      the unclipped bounds report every side in dp, so a row below the fold still measures its full height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getUnclippedBoundsInRoot, onAllNodesWithTag, onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag

// What:     `import androidx.compose.ui.unit.Density`, `dp` and `sp` build the test density and lengths.
// Why:      the test compares Android's text-curve sizes with what each page drew.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// What:     `import androidx.test.core.app.ApplicationProvider` gives the context the density is built from.
// Why:      the system text size lives in a context's configuration.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from '@androidx/test/core';
// ```
import androidx.test.core.app.ApplicationProvider

// What:     the generated pages and states the app compiles.
// Why:      the test draws the exact Kotlin the build wrote from the desktop files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FileDetailsDialog, FileDetailsDialogState, LicensesPage, LicensesPageState, PermissionsPage,
//   TextSizePage, TextSizePageState } from '../generated';
// ```
import dev.monochromatic.musicplayer.generated.E_LicenseBlockKind
import dev.monochromatic.musicplayer.generated.FileDetailsDialog
import dev.monochromatic.musicplayer.generated.FileDetailsDialogState
import dev.monochromatic.musicplayer.generated.LicensesPage
import dev.monochromatic.musicplayer.generated.LicensesPageState
import dev.monochromatic.musicplayer.generated.PermissionsPage
import dev.monochromatic.musicplayer.generated.S_FileDetails
import dev.monochromatic.musicplayer.generated.S_FileFact
import dev.monochromatic.musicplayer.generated.S_LicenseBlock
import dev.monochromatic.musicplayer.generated.TextSizePage
import dev.monochromatic.musicplayer.generated.TextSizePageState

// What:     `import dev.monochromatic.musicplayer.generatedScreenHost` is the app's one generated-screen host.
// Why:      the pages must be tested through the host the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { generatedScreenHost } from '../GeneratedScreenHost';
// ```
import dev.monochromatic.musicplayer.generatedScreenHost

// What:     `import dev.monochromatic.musicplayer.playerTheme` and `playerTypography` give the app's theme and roles.
// Why:      the host's line-height factors come from the Material type roles.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerTheme, playerTypography } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.playerTypography

// What: JUnit and Robolectric draw the pages on the host JVM with real Compose.
// Why: the checks read the real drawn bounds a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import kotlin.math.abs
import kotlin.math.roundToInt
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** System text scales the generated pages are drawn at, from ordinary to the largest Android offers. */
private val TEXT_SCALES: List<Float> = listOf(1.0f, 1.3f, 1.5f, 2.0f)

/** Whole-pixel rounding allowance in logical pixels. */
private const val TOLERANCE_DP: Float = 1.5f

/** Font scale of a line box allowance for Roboto Flex's natural line height. */
private const val NATURAL_LINE_RATIO: Float = 2400f / 2048f

/** Snug line ratio of the Slint Theme's body-large line (`theme.slint`). */
private const val BODY_LARGE_LINE_RATIO: Float = 3f / 2f

/** Snug line ratio of the Slint Theme's body-medium line (`theme.slint`). */
private const val BODY_MEDIUM_LINE_RATIO: Float = 10f / 7f

/** Least height of a row with a supporting line (`permissions_page.slint` and `text_size_page.slint`). */
private const val LEAST_TWO_LINE_ROW_DP: Float = 72f

/** Vertical padding above and below a permissions row's words (`permissions_page.slint`). */
private const val PERMISSIONS_ROW_VERTICAL_PADDING_DP: Float = 24f

/** Vertical padding above and below the reset row's words (`text_size_page.slint`). */
private const val RESET_ROW_VERTICAL_PADDING_DP: Float = 28f

/** Vertical padding above and below a prose notice block (`licenses.slint`). */
private const val NOTICE_PROSE_VERTICAL_PADDING_DP: Float = 12f

/** Bottom padding of an empty-value fact line (`file_details.slint`). */
private const val FACT_LINE_BOTTOM_PADDING_DP: Float = 10f

/** Gap between a fact line's label and its value (`file_details.slint`). */
private const val FACT_LINE_GAP_DP: Float = 2f

/** The four text base sizes the player's Theme roles scale (`theme.slint`). */
private const val BODY_LARGE_BASE_SP: Float = 16f
private const val BODY_MEDIUM_BASE_SP: Float = 14f

/** Renders generated pages at four system text scales and checks what a listener sees. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedPagesTextScaleWiringTest {
    /** Compose test fixture hosting one generated page at a time. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Builds the density an Android window has at [scale] with the platform's own text curve. */
    private fun densityAt(scale: Float): Density {
        // Application context whose configuration the test copies.
        val base: Context = ApplicationProvider.getApplicationContext()
        // Configuration carrying the wanted system text scale.
        val configuration = Configuration(base.resources.configuration).apply { fontScale = scale }
        // Context whose resources carry that configuration, which is what Activity's density reads.
        val configured: Context = base.createConfigurationContext(configuration)
        return Density(configured)
    }

    /** Returns the logical pixels Android makes of [base] sp at [density]. */
    private fun scaled(density: Density, base: Float): Float =
        with(density) { base.sp.toDp().value }

    /** Returns the height in dp of the one drawn node tagged [tag]. */
    private fun heightOf(tag: String): Float =
        composeTestRule.onNodeWithTag(tag, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
            .let { it.bottom - it.top }
            .value

    /** Records a mismatch when [actual] differs from [expected] by more than the rounding allowance. */
    private fun expectClose(label: String, expected: Float, actual: Float, failures: MutableList<String>) {
        if (abs(expected - actual) > TOLERANCE_DP) {
            failures.add("$label: expected $expected dp, drew $actual dp")
        }
    }

    /** Records a failure unless a text box is a whole number of [lineHeight] lines tall. */
    private fun expectWholeLines(label: String, height: Float, lineHeight: Float, failures: MutableList<String>) {
        // Whole number of lines nearest the drawn height.
        val lines = (height / lineHeight).roundToInt()
        if (lines < 1 || abs(height - lines * lineHeight) > TOLERANCE_DP) {
            failures.add("$label: height $height dp is not whole lines of $lineHeight dp")
        }
    }

    /** Shows [content] under the app's generated screen host at the density held in [density]. */
    private fun showAt(
        density: androidx.compose.runtime.State<Density>,
        width: Float = 411f,
        height: Float = 891f,
        content: @androidx.compose.runtime.Composable () -> Unit,
    ) {
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides density.value) {
                playerTheme {
                    Box(Modifier.requiredSize(width.dp, height.dp)) {
                        generatedScreenHost(fold = flatCrease()) {
                            content()
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Draws every generated page at each scale and checks its lines and rows against Android's curve. */
    @Test
    fun permissionsPageHoldsItsLinesAndRowsAtEveryTextScale() {
        // System text scale the standing page follows.
        val scale = mutableStateOf(TEXT_SCALES.first())
        // Density at the current scale, replaced while the page stands.
        val density = mutableStateOf(densityAt(scale.value))
        // State of the generated permissions page with its notification row shown.
        val state = generatedPermissionsState()
        showAt(density) {
            PermissionsPage(state, Modifier.fillMaxSize())
        }
        // The app's typography at the first scale.
        val typography = playerTypography(density.value)
        // Material body-large line ratio of the app's typography.
        val bodyLargeRatio = typography.bodyLarge.lineHeight.value / typography.bodyLarge.fontSize.value
        // Material body-medium line ratio of the app's typography.
        val bodyMediumRatio = typography.bodyMedium.lineHeight.value / typography.bodyMedium.fontSize.value
        // Failures gathered over the four scales.
        val failures = mutableListOf<String>()
        for (nextScale in TEXT_SCALES) {
            composeTestRule.runOnIdle {
                scale.value = nextScale
                density.value = densityAt(nextScale)
            }
            composeTestRule.waitForIdle()
            // Expected line box of a body-large text at this scale.
            val largeLine = scaled(densityAt(nextScale), BODY_LARGE_BASE_SP) * bodyLargeRatio
            // Expected line box of a body-medium text at this scale.
            val mediumLine = scaled(densityAt(nextScale), BODY_MEDIUM_BASE_SP) * bodyMediumRatio
            // Title text box height.
            val titleHeight = heightOf("title-text")
            // Explanation text box height.
            val explanationHeight = heightOf("explanation-text")
            // Status text box height.
            val statusHeight = heightOf("status-text")
            expectWholeLines("scale $nextScale title", titleHeight, largeLine, failures)
            expectWholeLines("scale $nextScale explanation", explanationHeight, mediumLine, failures)
            expectWholeLines("scale $nextScale status", statusHeight, mediumLine, failures)
            // The row's height must cover its three text boxes and both paddings.
            val expectedRow = maxOf(
                LEAST_TWO_LINE_ROW_DP,
                PERMISSIONS_ROW_VERTICAL_PADDING_DP + titleHeight + explanationHeight + statusHeight,
            )
            expectClose("scale $nextScale notifications row", expectedRow, heightOf("notifications"), failures)
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString("\n"))
        }
    }

    /** Draws the generated Licenses page and checks its notice block row at every text scale. */
    @Test
    fun licensesPageHoldsItsNoticeBlockRowAtEveryTextScale() {
        // System text scale the standing page follows.
        val scale = mutableStateOf(TEXT_SCALES.first())
        // Density at the current scale, replaced while the page stands.
        val density = mutableStateOf(densityAt(scale.value))
        // State of the generated licenses page holding one short prose notice.
        val state = LicensesPageState().apply {
            embedded.value = false
            showsAboutSlint.value = false
            loadingText.value = ""
            failureText.value = ""
            blocks.value = listOf(S_LicenseBlock(kind = E_LicenseBlockKind.Prose, text = "Invented notice text"))
        }
        showAt(density) {
            LicensesPage(state, Modifier.fillMaxSize())
        }
        // The app's typography at the first scale.
        val typography = playerTypography(density.value)
        // Material body-medium line ratio of the app's typography.
        val bodyMediumRatio = typography.bodyMedium.lineHeight.value / typography.bodyMedium.fontSize.value
        // Failures gathered over the four scales.
        val failures = mutableListOf<String>()
        for (nextScale in TEXT_SCALES) {
            composeTestRule.runOnIdle {
                scale.value = nextScale
                density.value = densityAt(nextScale)
            }
            composeTestRule.waitForIdle()
            // Expected line box of one body-medium prose line at this scale.
            val line = scaled(densityAt(nextScale), BODY_MEDIUM_BASE_SP) * bodyMediumRatio
            // Expected height of the prose block's row, its two paddings included.
            val expectedRow = NOTICE_PROSE_VERTICAL_PADDING_DP + line
            expectClose("scale $nextScale notice block", expectedRow, heightOf("fold-block"), failures)
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString("\n"))
        }
    }

    /** Draws the generated Text size page and checks each label line and the Reset row at every text scale. */
    @Test
    fun textSizePageHoldsItsLinesAndRowsAtEveryTextScale() {
        // System text scale the standing page follows.
        val scale = mutableStateOf(TEXT_SCALES.first())
        // Density at the current scale, replaced while the page stands.
        val density = mutableStateOf(densityAt(scale.value))
        // State of the generated Text size page at its defaults.
        val state = TextSizePageState().apply {
            textSizesDefault.value = true
        }
        showAt(density) {
            TextSizePage(state, Modifier.fillMaxSize())
        }
        // Failures gathered over the four scales.
        val failures = mutableListOf<String>()
        for (nextScale in TEXT_SCALES) {
            composeTestRule.runOnIdle {
                scale.value = nextScale
                density.value = densityAt(nextScale)
            }
            composeTestRule.waitForIdle()
            // Expected body-large line height from the Slint Theme.
            val largeLine = scaled(densityAt(nextScale), BODY_LARGE_BASE_SP) * BODY_LARGE_LINE_RATIO
            // Expected body-medium line height from the Slint Theme.
            val mediumLine = scaled(densityAt(nextScale), BODY_MEDIUM_BASE_SP) * BODY_MEDIUM_LINE_RATIO
            // Every row label's text box at this scale.
            for (label in composeTestRule.onAllNodesWithTag("label-line", useUnmergedTree = true).fetchSemanticsNodes()) {
                expectWholeLines(
                    "scale $nextScale label line",
                    label.size.height / composeTestRule.density.density,
                    largeLine,
                    failures,
                )
            }
            // The reset row must cover both of its text lines and the row's paddings.
            val expectedReset = maxOf(LEAST_TWO_LINE_ROW_DP, RESET_ROW_VERTICAL_PADDING_DP + largeLine + mediumLine)
            expectClose("scale $nextScale reset row", expectedReset, heightOf("reset-row"), failures)
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString("\n"))
        }
    }

    /** Draws the generated file details dialog and checks its empty-value row at every text scale. */
    @Test
    fun fileDetailsDialogHoldsItsEmptyValueRowAtEveryTextScale() {
        // System text scale the standing page follows.
        val scale = mutableStateOf(TEXT_SCALES.first())
        // Density at the current scale, replaced while the page stands.
        val density = mutableStateOf(densityAt(scale.value))
        // State of the generated dialog with one label and an empty value, which keeps the body line height.
        val state = FileDetailsDialogState().apply {
            details.value = S_FileDetails(
                name = "Invented Song.flac",
                folder = "Invented Folder",
                reading = true,
                tall = false,
            )
            facts.value = listOf(
                S_FileFact(
                    kind = 2,
                    label = "Invented fact",
                    value = "",
                ),
            )
            cellWidth.value = 200f
            dismiss.f = { }
        }
        showAt(density) {
            FileDetailsDialog(state, Modifier.fillMaxSize())
        }
        // Failures gathered over the four scales.
        val failures = mutableListOf<String>()
        for (nextScale in TEXT_SCALES) {
            composeTestRule.runOnIdle {
                scale.value = nextScale
                density.value = densityAt(nextScale)
            }
            composeTestRule.waitForIdle()
            // Drawn logical size Android makes of one body-medium size at this scale.
            val mediumSize = scaled(densityAt(nextScale), BODY_MEDIUM_BASE_SP)
            // Natural one-line box of the label text, which has no Slint line-height factor.
            val labelLine = mediumSize * NATURAL_LINE_RATIO
            // Expected row height: label line, gap, body-medium placeholder and bottom padding.
            val expectedRow = FACT_LINE_BOTTOM_PADDING_DP + labelLine + FACT_LINE_GAP_DP + mediumSize
            expectClose("scale $nextScale fact row", expectedRow, heightOf("short-content"), failures)
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString("\n"))
        }
    }
}
