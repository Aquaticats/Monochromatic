package dev.monochromatic.composeslints

// What: `import android.graphics.Typeface` loads the shared Inter font file for Compose text.
// Why: Slint's measured cuts and Compose's cuts are only comparable when both draw the same font.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android Typeface, used through Compose's FontFamily
// ```
import android.graphics.Typeface

// What: `import androidx.compose.material3.*` brings Material 3's theme and base text style.
// Why: the generated window draws inside the app's Material theme and inherits the test's font and text motion.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme

// What: `import androidx.compose.runtime.CompositionLocalProvider` supplies the test's text style.
// Why: the text style carries the shared font, no letter spacing and linear subpixel advances like Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `import androidx.compose.ui.semantics.SemanticsActions` reaches a drawn text's layout result.
// Why: the test reads the visible lines and the ellipsis from the real Compose text layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions

// What: `import androidx.compose.ui.test.*` brings the Compose test rule and text finders.
// Why: the test draws the generated window and finds each text by the words a listener hears in full.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText

// What: `import androidx.compose.ui.text.TextLayoutResult` is the measured text layout with lines and ellipsis.
// Why: Slint's visible cut lines are compared with Compose's own line ends.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutResult } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult

// What: `import androidx.compose.ui.text.TextStyle` gives the text its shared font and line settings.
// Why: the bench's measured width equality needs no letter spacing, natural line height and animated motion.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle

// What: `import androidx.compose.ui.text.font.FontFamily` wraps the loaded Inter typeface.
// Why: Material text takes a font family rather than an Android Typeface.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontFamily } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontFamily

// What: `import androidx.compose.ui.text.style.TextMotion` turns on linear subpixel advances.
// Why: Slint shapes with fractional advances and Android's default rounds each glyph, changing the cut.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextMotion } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextMotion

// What: `import androidx.compose.ui.unit.*` supplies sp and an unspecified line height.
// Why: Slint's font sizes are logical pixels at 100 percent and the line height is the font's natural one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextUnit, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp

// What: `import dev.monochromatic.composeslints.screens.*` imports the generated max-lines window.
// Why: the test renders the exact Kotlin the generator wrote from the song title's line limit.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaxLines, MaxLinesState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.MaxLines
import dev.monochromatic.composeslints.screens.MaxLinesState

// What: `import java.io.File` reads the Slint measurement file and the shared font file.
// Why: Slint's cut lines and the font live in the checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// ```
import java.io.File

// What: `import org.json.JSONObject` parses Slint's measurement file.
// Why: the expected visible lines come from Slint's drawn screenshot, never from the test source.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(text)
// ```
import org.json.JSONObject

// What: `import org.junit.*` brings assertions, the rule field and the test annotations.
// Why: one Robolectric case draws the window and checks every script's cut.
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

// What: `class GeneratedMaxLinesTest` holds the drawn check for the two-line limit and its ellipsis.
// Why: a title cut by Slint and Compose must end at the same letter in Latin, Chinese and with an emoji at the cut.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated max-lines', () => { it('cuts where Slint cuts', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w200dp-h200dp-mdpi")
class GeneratedMaxLinesTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the Compose test rule draws it and exposes each text's layout result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `maxLinesCutsWhereSlintDoesInThreeScripts` draws the window and compares each visible last line.
    // Why: the ellipsis must land at Slint's letter, never split an emoji and never cut before max-lines two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('cuts where Slint cuts in Latin, Chinese and around an emoji', () => { ... });
    // ```
    @Test
    fun maxLinesCutsWhereSlintDoesInThreeScripts() {
        // The checkout root holding the shared font and Slint's measurement file.
        val repositoryRoot = File(
            System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"),
        )
        // Slint's measurements of the matching fixture, keyed by fixture file name.
        val fixture = JSONObject(
            File(
                repositoryRoot,
                "package/compose-from-slint/compose-support/fixtures/slint_max_lines_measurements.json",
            ).readText(),
        ).getJSONObject("slint_max_lines.slint")
        // Each element's visible lines, read from Slint's screenshot capture named beside them.
        val elements = fixture.getJSONObject("elements")
        // The shared Inter font family.
        val inter = FontFamily(
            Typeface.createFromFile(
                File(repositoryRoot, "package/music-player/desktop-app/ui/fonts/InterVariable.ttf"),
            ),
        )
        // The generated state of the three text lines.
        val state = MaxLinesState()
        // Draw the generated window with the shared font and Slint's text advance flags.
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = inter,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    MaxLines(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // Latin words wrap to two lines and end after Cedar, as Slint's capture shows.
        assertVisibleLines("Alder Birch Cedar Dogwood Elm Fir", elements.getJSONObject("latin"))
        // Chinese characters wrap to two lines and end after 柳, as Slint's capture shows.
        assertVisibleLines("松树桦树雪松柳树云杉冷杉", elements.getJSONObject("chinese"))
        // Emoji wrap to two lines and end after the sprout, with no emoji split at the cut.
        assertVisibleLines("🌲🌳🌿🍃🌱🌵🎄", elements.getJSONObject("emoji"))
    }

    // What: `assertVisibleLines(fullText, expected)` compares Compose's two visible lines with Slint's capture.
    // Why: a screen reader still hears the full text while the drawn lines end where Slint ends them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function assertVisibleLines(fullText: string, expected: JSONObject): void { ... }
    // ```
    private fun assertVisibleLines(
        fullText: String,
        expected: JSONObject,
    ) {
        // The text node is found by the full words a listener hears.
        val node = composeTestRule.onNodeWithText(fullText)
        node.assertExists()
        // The text layout result the node reports to accessibility services.
        val results = ArrayList<TextLayoutResult>()
        composeTestRule.runOnIdle {
            node.fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult].action?.invoke(results)
        }
        // Exactly one layout result belongs to the one text node.
        assertEquals(1, results.size)
        // The measured layout of the text.
        val layout = results[0]
        // The two-line limit holds.
        assertEquals(2, layout.lineCount)
        // The laid-out visible text the accessibility layout reports.
        val laidOutText = layout.layoutInput.text.text
        // The lines Slint's capture shows.
        val visibleLines = expected.getJSONArray("visibleLines")
        // The first line's visible text.
        val firstLine = laidOutText.substring(layout.getLineStart(0), layout.getLineEnd(0)).trimEnd()
        // The second line's visible text, which ends in Slint's ellipsis.
        val secondLine = laidOutText.substring(layout.getLineStart(1), layout.getLineEnd(1)).trimEnd()
        // Both lines match Slint's drawn capture.
        assertEquals(visibleLines.getString(0), firstLine)
        assertTrue(secondLine.endsWith("…"))
        assertEquals(visibleLines.getString(1), secondLine.removeSuffix("…"))
    }
}
