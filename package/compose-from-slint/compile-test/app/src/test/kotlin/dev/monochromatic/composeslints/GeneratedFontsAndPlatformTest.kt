package dev.monochromatic.composeslints

// What: `android.content.res.Configuration` carries Android's font scale beside the display metrics.
// Why: the font file loader reads the context configuration's font scale when it resolves an sp optical size.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android Configuration carries fontScale
// ```
import android.content.res.Configuration
// What: `androidx.compose.material3.MaterialTheme` gives the generated screens their Material defaults.
// Why: the windows draw inside the same theme the app supplies.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.CompositionLocalProvider` supplies the host font answer and the device density.
// Why: the test supplies a Roboto Flex host and changes the text scale around the same screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
// What: `androidx.compose.runtime.getValue`, `mutableStateOf` and `setValue` drive the changing text scale.
// Why: one Compose rule draws 100 and 200 percent in sequence.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.platform.LocalDensity` supplies the device density and font scale.
// Why: 200 percent text is a font scale of two in the same density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.semantics.SemanticsActions` reaches a drawn text's layout result.
// Why: the test reads each text's measured width from Compose's own text layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions
// What: `androidx.compose.ui.test.*` brings the Compose test rule, tag finders and a touch swipe.
// Why: the test draws the generated windows, reads their text bounds and scrolls the list as a finger does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, onNodeWithText, performTouchInput, swipeUp } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
// What: `androidx.compose.ui.text.TextLayoutResult` is the measured text layout with its width in pixels.
// Why: the width of each name is compared with Slint's own measured width.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutResult } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult
// What: `androidx.compose.ui.text.font.Font` and `FontFamily` build a variable font family with per-text axes.
// Why: the host answers each font request with Roboto Flex at the requested optical size and grade.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Font, FontFamily, FontStyle, FontVariation, FontWeight } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
// What: `androidx.compose.ui.unit.Density`, `sp` and `dp` build the device answer and text sizes.
// Why: the fixture runs at mdpi so logical pixels equal dp and sp at 100 percent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: `dev.monochromatic.composeslints.screens.*` imports the generated windows under test.
// Why: the test renders the exact Kotlin the generator wrote from the font and platform examples.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontScroll, FontScrollState, FontVariations, FontVariationsState, PlatformOs, PlatformOsState, WindowIcon, WindowIconState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.FontScroll
import dev.monochromatic.composeslints.screens.FontScrollState
import dev.monochromatic.composeslints.screens.FontVariations
import dev.monochromatic.composeslints.screens.FontVariationsState
import dev.monochromatic.composeslints.screens.PlatformOs
import dev.monochromatic.composeslints.screens.PlatformOsState
import dev.monochromatic.composeslints.screens.WindowIcon
import dev.monochromatic.composeslints.screens.WindowIconState
// What: `dev.monochromatic.composeslints.screens.support.*` imports the generated font host and platform answer.
// Why: a generated screen asks the host for its family and reads the host's operating system.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalSlintFontHost, OperatingSystemType, SlintFontAxis, SlintFontHost, SlintFontRequest, SlintPlatform } from './screens/support';
// ```
import dev.monochromatic.composeslints.screens.support.LocalSlintFontHost
import dev.monochromatic.composeslints.screens.support.OperatingSystemType
import dev.monochromatic.composeslints.screens.support.SlintFontAxis
import dev.monochromatic.composeslints.screens.support.SlintFontHost
import dev.monochromatic.composeslints.screens.support.SlintFontRequest
import dev.monochromatic.composeslints.screens.support.SlintPlatform
// What: `java.io.File` reads the Roboto Flex file and Slint's measured widths.
// Why: both apps draw with the bundled font, and Slint owns the expected numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// ```
import java.io.File
// What: `org.json.JSONObject` parses the Slint measurement file.
// Why: the expected widths come from the viewer run, never from a copy in the test.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(text)
// ```
import org.json.JSONObject
// What: `org.junit.*` brings assertions, the rule field and the annotations.
// Why: the cases run under Robolectric with native text shaping.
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
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `robotoFlexFamilyFor(request, fontFile)` builds a Compose family with the requested axes.
// Why: the host answers one family for one name and its axes, as the Android app's Roboto Flex family does.
//
// In TS you'd write (pseudocode):
// ```ts
// function robotoFlexFamilyFor(request: SlintFontRequest, fontFile: File): FontFamily { ... }
// ```
private fun robotoFlexFamilyFor(
    request: SlintFontRequest,
    fontFile: File,
): FontFamily {
    // The weights the player's Material styles ask for.
    val weights = listOf(FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold)
    // One family entry per weight, each carrying the requested axes.
    return FontFamily(
        weights.map { weight ->
            // The variation settings for this entry, with weight first unless axes override it.
            val settings = ArrayList<FontVariation.Setting>()
            // A wght axis in the request replaces the entry's own weight.
            if (request.axes.none { axis -> axis.tag.equals("wght", ignoreCase = true) }) {
                settings.add(FontVariation.weight(weight.weight))
            }
            // Each requested axis becomes the same Compose variation setting.
            for (axis in request.axes) {
                when (axis.tag.lowercase()) {
                    // Optical size is a sp value in Compose, so system text scale grows it with the text.
                    "opsz" -> settings.add(FontVariation.opticalSizing(axis.value.sp))
                    // Grade changes stroke weight without moving widths.
                    "grad" -> settings.add(FontVariation.grade(axis.value.toInt()))
                    // Weight selects the wght axis.
                    "wght" -> settings.add(FontVariation.weight(axis.value.toInt()))
                    // Any other four-letter axis passes through.
                    else -> settings.add(FontVariation.Setting(axis.tag, axis.value))
                }
            }
            // The font file entry for this weight and these axes.
            Font(
                file = fontFile,
                weight = weight,
                style = FontStyle.Normal,
                variationSettings = FontVariation.Settings(*settings.toTypedArray()),
            )
        },
    )
}

// What: `class GeneratedFontsAndPlatformTest` holds the drawn checks for fonts, platform answers and icons.
// Why: a listener sees the same text widths as Slint, one family per request, and the host's OS answer.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated fonts and platform', () => { it('...', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w600dp-h600dp-mdpi")
class GeneratedFontsAndPlatformTest {
    // What: `composeTestRule` hosts the generated windows in an empty activity.
    // Why: the rule draws them and exposes each text's layout result and bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `repositoryRoot()` reads the checkout path passed by Gradle.
    // Why: the bundled font and Slint's measurement file live in the checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function repositoryRoot(): File { return new File(System.getProperty('composeSupport.repoRoot')); }
    // ```
    private fun repositoryRoot(): File = File(
        System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"),
    )

    // What: `textWidth(tag)` reads one drawn text's measured width in logical pixels.
    // Why: the width is what Slint's preferred-width reports and what the test compares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function textWidth(tag: string): number { const results = []; node.fetch(...GetTextLayoutResult).invoke(results); return results[0].layoutInput.size.width / density; }
    // ```
    private fun textWidth(tag: String): Float {
        // The layout results the semantics action fills.
        val results = ArrayList<TextLayoutResult>()
        // Invoke the layout action on the node with this written id.
        composeTestRule.runOnIdle {
            composeTestRule.onNodeWithTag(tag, useUnmergedTree = true)
                .fetchSemanticsNode()
                .config[SemanticsActions.GetTextLayoutResult]
                .action
                ?.invoke(results)
        }
        // The one text node reports one layout result.
        assertEquals("text layout results for $tag", 1, results.size)
        // Return its width in logical pixels.
        return results[0].size.width.toFloat() / composeTestRule.density.density
    }

    // What: `namesMatchSlintInThreeScriptsPlainAndGradedAtBothTextScales` checks the measured widths.
    // Why: grade 150 changes no glyph width and both scales must match Slint's own numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('names have Slint widths plain and graded at 100 and 200 percent', () => { ... });
    // ```
    @Test
    fun namesMatchSlintInThreeScriptsPlainAndGradedAtBothTextScales() {
        // The checkout root holding the font and Slint's measurement file.
        val root = repositoryRoot()
        // The bundled Roboto Flex font file both sides draw with.
        val fontFile = File(root, "package/font/roboto-flex/android-res/font/roboto_flex.ttf")
        // Slint's measured widths, keyed by element id and text scale.
        val measurements = JSONObject(
            File(
                root,
                "package/compose-from-slint/compose-support/fixtures/slint_font_variations_measurements.json",
            ).readText(),
        ).getJSONObject("font_variations.slint").getJSONObject("widths")
        // Counts the families the host makes.
        var familiesMade = 0
        // The family names and axes the host was asked for.
        val requests = ArrayList<SlintFontRequest>()
        // The host answer that records each request and builds Roboto Flex with its axes.
        val host = SlintFontHost { request ->
            familiesMade += 1
            requests.add(request)
            robotoFlexFamilyFor(request, fontFile)
        }
        // The generated state of the measured names.
        val state = FontVariationsState()
        // The text scale drawn now: 1 is 100 percent and 2 is 200 percent.
        val scale = mutableStateOf(1f)
        // Update Android's own font scale so the file font loader resolves an sp optical size at that scale.
        fun setFontScale(value: Float) {
            val application = RuntimeEnvironment.getApplication()
            val config = Configuration(application.resources.configuration)
            config.fontScale = value
            application.resources.updateConfiguration(config, application.resources.displayMetrics)
        }
        setFontScale(1f)
        // Draw the generated window at the selected text scale.
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalSlintFontHost provides host,
                LocalDensity provides Density(inherited.density, scale.value),
            ) {
                MaterialTheme {
                    FontVariations(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // The three scripts, each with a plain and a graded name.
        val scripts = listOf("latin", "cyrillic", "greek")
        for (textScale in listOf(1, 2)) {
            // Select 100 or 200 percent text and let the window settle.
            composeTestRule.runOnIdle {
                setFontScale(textScale.toFloat())
                scale.value = textScale.toFloat()
            }
            composeTestRule.waitForIdle()
            println("DEBUG scale=$textScale requests=$requests families=$familiesMade configFontScale=${RuntimeEnvironment.getApplication().resources.configuration.fontScale}")
            for (tag in listOf("latinPlain", "latinGraded")) {
                val results = ArrayList<TextLayoutResult>()
                composeTestRule.runOnIdle {
                    composeTestRule.onNodeWithTag(tag, useUnmergedTree = true)
                        .fetchSemanticsNode()
                        .config[SemanticsActions.GetTextLayoutResult]
                        .action
                        ?.invoke(results)
                }
                println("DEBUG $tag scale=$textScale width=${results[0].size.width} height=${results[0].size.height} density=${results[0].layoutInput.density} style=${results[0].layoutInput.style}")
            }
            for (script in scripts) {
                // Slint's width for this name at this size.
                val expected = measurements.getJSONObject(script).getDouble((textScale * 100).toString()).toFloat()
                // The drawn width of the plain name.
                val plain = textWidth("${script}Plain")
                // The drawn width of the grade 150 name.
                val graded = textWidth("${script}Graded")
                // Grade changes no width.
                assertEquals("$script grade 150 width at $textScale", plain.toDouble(), graded.toDouble(), 0.05)
                // The plain name matches Slint's preferred width at the same size.
                assertEquals("$script plain width at $textScale against Slint", expected.toDouble(), plain.toDouble(), 1.5)
                // The grade 150 name matches Slint's preferred width at the same size.
                assertEquals("$script graded width at $textScale against Slint", expected.toDouble(), graded.toDouble(), 1.5)
            }
        }
        // Every request asks the host for the tied family by name with an optical size and a grade axis.
        assertTrue("host was asked for a family", requests.isNotEmpty())
        for (request in requests) {
            assertEquals("Roboto Flex", request.family)
            assertTrue(request.axes.any { axis -> axis.tag == "opsz" })
            assertTrue(request.axes.any { axis -> axis.tag == "GRAD" })
        }
        // At each text scale the three scripts at two grades share two families, so both scales make four in all.
        assertEquals("families made", 4, familiesMade)
    }

    // What: `scrollingTheFontListCreatesNoFamilyTwice` scrolls the generated list and counts host answers.
    // Why: a scroll must reuse the family whose name and axes did not change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('a scroll makes no new font family', () => { ... });
    // ```
    @Test
    fun scrollingTheFontListCreatesNoFamilyTwice() {
        // The checkout root holding the bundled font.
        val root = repositoryRoot()
        // The bundled Roboto Flex font file both sides draw with.
        val fontFile = File(root, "package/font/roboto-flex/android-res/font/roboto_flex.ttf")
        // Counts the families the host makes.
        var familiesMade = 0
        // The host answer that records each request and builds Roboto Flex with its axes.
        val host = SlintFontHost { request ->
            familiesMade += 1
            robotoFlexFamilyFor(request, fontFile)
        }
        // The generated state of the song list.
        val state = FontScrollState()
        // Draw the generated list with its host.
        composeTestRule.setContent {
            CompositionLocalProvider(LocalSlintFontHost provides host) {
                MaterialTheme {
                    FontScroll(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // The first draw asked for the plain and graded families once each.
        val before = familiesMade
        assertTrue("the first draw made the font families", before > 0)
        // Scroll the list as a finger does.
        composeTestRule.onRoot().performTouchInput { swipeUp() }
        composeTestRule.waitForIdle()
        // The scroll created no family again.
        assertEquals("families after a scroll", before, familiesMade)
        // Writing a scroll offset takes the same route and creates none either.
        composeTestRule.runOnIdle { state.results.contentY.set(-120f) }
        composeTestRule.waitForIdle()
        assertEquals("families after a scroll offset", before, familiesMade)
    }

    // What: `platformOsReadsTheHostAnswer` changes the host's OS answer and checks the drawn description.
    // Why: an Android host answers android so the Linux-only description stays empty, and another host can fill it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('Platform.os reads the host answer', () => { ... });
    // ```
    @Test
    fun platformOsReadsTheHostAnswer() {
        // The generated state of the operating system example.
        val state = PlatformOsState()
        // Restore the host answer after the case.
        try {
            // Start from the Android answer.
            SlintPlatform.os = OperatingSystemType.Android
            // Draw the generated window.
            composeTestRule.setContent {
                MaterialTheme {
                    PlatformOs(state)
                }
            }
            composeTestRule.waitForIdle()
            // On Android the Linux-only description is empty and the fallback word draws.
            composeTestRule.onNodeWithText("plain").assertExists()
            // A Linux host gets the elapsed time as its description.
            composeTestRule.runOnIdle { SlintPlatform.os = OperatingSystemType.Linux }
            composeTestRule.waitForIdle()
            composeTestRule.onNodeWithText("1:20").assertExists()
        } finally {
            // Put the host answer back to Android for the other tests.
            SlintPlatform.os = OperatingSystemType.Android
        }
    }

    // What: `windowIconIsAcceptedAndDrawsTheRestOfTheWindow` draws the icon window.
    // Why: Android has no window icon, so the icon is accepted and nothing of the window is lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('window icon degrades and the label draws', () => { ... });
    // ```
    @Test
    fun windowIconIsAcceptedAndDrawsTheRestOfTheWindow() {
        // The generated state of the window with an icon.
        val state = WindowIconState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                WindowIcon(state)
            }
        }
        composeTestRule.waitForIdle()
        // The window title and its label still draw.
        assertEquals("Lantern", state.title.value)
        composeTestRule.onNodeWithText("Lantern window").assertExists()
    }
}
