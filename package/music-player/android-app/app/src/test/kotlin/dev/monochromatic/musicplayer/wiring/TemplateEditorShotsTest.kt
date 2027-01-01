// Temporary picture capture of the template editor page, skipped unless MUSIC_PLAYER_TEMPLATE_SHOTS names the folder
// the pictures go to. The same file draws the hand-written page and the generated one on the conditions the report
// compares: light and dark, 100 and 200 percent text, phone, narrow, wide, right to left, a mistake, help and a
// three-line template.

// What:     `package ...wiring` places this capture beside the other rendered tests.
// Why:      The cases draw the real editor and save its pixels for the old and new comparison.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.graphics.Bitmap` writes the captured picture as a PNG.
// Why:      The pictures are compared outside the test.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ImageData } from 'canvas';
// ```
import android.graphics.Bitmap

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the text scale and reading direction.
// Why:      The picture cases draw at 200 percent and in right-to-left reading without changing the device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Provider } from 'react';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.ui.graphics.asAndroidBitmap` turns the captured image into a PNG.
// Why:      The picture is written to the folder named by the environment variable.
//
// In TS you'd write (pseudocode):
// ```ts
// // canvas.toDataURL() gives PNG bytes.
// ```
import androidx.compose.ui.graphics.asAndroidBitmap

// What:     `import androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` hold the case's scale and
//           direction.
// Why:      One picture per scale and direction is drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useDensity, useLayoutDirection } from 'compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import androidx.compose.ui.test.captureToImage`, `onRoot` and `createComposeRule` draw and read the window.
// Why:      The picture is the drawn pixels of the real page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render, screen } from '@testing-library/react';
// ```
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot

// What:     `import androidx.compose.ui.unit.Density` and `LayoutDirection` carry those two values.
// Why:      The composition providers take them as values.
//
// In TS you'd write (pseudocode):
// ```ts
// // types only
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection

// What:     `import dev.monochromatic.musicplayer` brings in the editor, theme, state types and actions.
// Why:      The pictures are of the production screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { templateEditor, playerTheme, TemplateEditorActions } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.TemplateEditorActions
import dev.monochromatic.musicplayer.core.TemplateEditorEdit
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.templateEditor

// What:     `import java.io.File` writes each picture into the requested folder.
// Why:      The folder is named by the environment variable and created when missing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { writeFileSync, mkdirSync } from 'node:fs';
// ```
import java.io.File

// What:     `import org.junit.*` brings in the Compose rule and the test annotations.
// Why:      Each condition is one case with its own device qualifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test, describe } from 'test';
// ```
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder the pictures go to, or unset to skip the capture. */
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_TEMPLATE_SHOTS"

/** Environment variable naming the file prefix, "old" or "new". */
private const val SHOTS_PREFIX_VARIABLE: String = "MUSIC_PLAYER_TEMPLATE_PREFIX"

/** Qualifiers of a narrow phone in light. */
private const val NARROW_LIGHT_QUALIFIERS: String = "w320dp-h640dp-xhdpi"

/** Qualifiers of a narrow phone in dark. */
private const val NARROW_DARK_QUALIFIERS: String = "w320dp-h640dp-night-xhdpi"

/** Qualifiers of the wide unfolded inner panel in light. */
private const val WIDE_LIGHT_QUALIFIERS: String = "w851dp-h700dp-xxhdpi"

/** Qualifiers of the wide unfolded inner panel in dark. */
private const val WIDE_DARK_QUALIFIERS: String = "w851dp-h700dp-night-xxhdpi"

/** A template with an unknown field, so the field shows a mistake sentence. */
private const val MISTAKE_TEMPLATE: String = "\$mi(peek)\$"

/** A valid template whose caret inside its format argument shows the typing help. */
private const val HELP_TEMPLATE: String = "\$tf(mi(len), m:ss)\$"

/** Caret offset inside the format argument of [HELP_TEMPLATE], between the colon and the s. */
private const val HELP_CARET: Int = 15

/** A template long enough to take three lines in the field on the phone. */
private const val THREE_LINE_TEMPLATE: String =
    "A template that takes three lines: \$mi(title)\$ then \$mi(file)\$ then \$mi(folder)\$ and more words to reach " +
        "the third line."

/** Fixed clock so nothing animates during the capture. */
private const val SETTLE_MS: Long = 0L

/** Empty editor actions: the rendered cases only read the picture. */
private val NO_ACTIONS: TemplateEditorActions = TemplateEditorActions(
    onEdit = { },
    onFocusChanged = { },
    onInsertField = { },
    onReset = { },
    onBack = { },
)

// What:     `class TemplateEditorShotsTest` captures the template editor at the conditions the report compares.
// Why:      The old drawing and the generated one are pictured side by side in the same frames.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('template editor pictures', () => { /* cases per condition */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class TemplateEditorShotsTest {
    /** Compose rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** File name prefix of this run, "old" or "new". */
    private val prefix: String = System.getenv(SHOTS_PREFIX_VARIABLE) ?: "shot"

    /** Output folder named by the environment, or null to skip. */
    private val folder: File? = System.getenv(SHOTS_FOLDER_VARIABLE)?.let { name ->
        File(name).apply { mkdirs() }
    }

    /** Editor state holding one template text with the caret at [caret]. */
    private fun stateWith(text: String, caret: Int, focused: Boolean = false): TemplateEditorState =
        TemplateEditorState.initial(emptyList())
            .withEdit(TemplateEditorEdit(text = text, selectionStart = caret, selectionEnd = caret))
            .withFocus(focused)

    /** Draws the real editor page on one state, at [fontScale] and [direction]. */
    private fun draw(
        state: TemplateEditorState,
        fontScale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
    ) {
        assumeTrue(System.getenv(SHOTS_FOLDER_VARIABLE) != null)
        composeTestRule.setContent {
            /** Display density with the case's text scale. */
            val inherited: Density = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    templateEditor(state = state, actions = NO_ACTIONS)
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(SETTLE_MS)
        composeTestRule.waitForIdle()
    }

    /** Saves the drawn window as `<prefix>-<name>.png` when the shots folder is set. */
    private fun capture(name: String) {
        /** Folder the pictures go to, or null when the capture is skipped. */
        val target: File = folder ?: return
        /** Drawn pixels of the window. */
        val bitmap = composeTestRule.onRoot().captureToImage().asAndroidBitmap()
        File(target, "$prefix-$name.png").outputStream().use { out ->
            bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    /** Ordinary, mistake, help and three-line states used across the conditions. */
    private fun ordinaryState(): TemplateEditorState =
        TemplateEditorState.initial(emptyList())

    /** Captures the ordinary page on the phone in light. */
    @Test
    fun phone100Light() { draw(ordinaryState()); capture("phone100-light") }

    /** Captures the ordinary page on the phone in dark. */
    @Test
    @Config(qualifiers = COVER_DARK)
    fun phone100Dark() { draw(ordinaryState()); capture("phone100-dark") }

    /** Captures the ordinary page on the phone at 200 percent text in light. */
    @Test
    fun phone200Light() { draw(ordinaryState(), fontScale = 2f); capture("phone200-light") }

    /** Captures the ordinary page on the phone at 200 percent text in dark. */
    @Test
    @Config(qualifiers = COVER_DARK)
    fun phone200Dark() { draw(ordinaryState(), fontScale = 2f); capture("phone200-dark") }

    /** Captures the ordinary page on a narrow phone in light. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun narrow100Light() { draw(ordinaryState()); capture("narrow100-light") }

    /** Captures the ordinary page on a narrow phone in dark. */
    @Test
    @Config(qualifiers = NARROW_DARK_QUALIFIERS)
    fun narrow100Dark() { draw(ordinaryState()); capture("narrow100-dark") }

    /** Captures the ordinary page in the wide unfolded window in light. */
    @Test
    @Config(qualifiers = WIDE_LIGHT_QUALIFIERS)
    fun wide100Light() { draw(ordinaryState()); capture("wide100-light") }

    /** Captures the ordinary page in the wide unfolded window in dark. */
    @Test
    @Config(qualifiers = WIDE_DARK_QUALIFIERS)
    fun wide100Dark() { draw(ordinaryState()); capture("wide100-dark") }

    /** Captures the ordinary page in right-to-left reading in light. */
    @Test
    fun rtl100Light() { draw(ordinaryState(), direction = LayoutDirection.Rtl); capture("rtl100-light") }

    /** Captures the ordinary page in right-to-left reading in dark. */
    @Test
    @Config(qualifiers = COVER_DARK)
    fun rtl100Dark() { draw(ordinaryState(), direction = LayoutDirection.Rtl); capture("rtl100-dark") }

    /** Captures a mistake in the template in light. */
    @Test
    fun mistakeLight() { draw(stateWith(MISTAKE_TEMPLATE, MISTAKE_TEMPLATE.length)); capture("mistake-light") }

    /** Captures a mistake in the template in dark. */
    @Test
    @Config(qualifiers = COVER_DARK)
    fun mistakeDark() { draw(stateWith(MISTAKE_TEMPLATE, MISTAKE_TEMPLATE.length)); capture("mistake-dark") }

    /** Captures the typing help shown in light. */
    @Test
    fun helpLight() { draw(stateWith(HELP_TEMPLATE, HELP_CARET, focused = true)); capture("help-light") }

    /** Captures the typing help shown in dark. */
    @Test
    @Config(qualifiers = COVER_DARK)
    fun helpDark() { draw(stateWith(HELP_TEMPLATE, HELP_CARET, focused = true)); capture("help-dark") }

    /** Captures a template of three lines in light. */
    @Test
    fun threeLinesLight() {
        draw(stateWith(THREE_LINE_TEMPLATE, THREE_LINE_TEMPLATE.length))
        capture("three-lines-light")
    }

    /** Captures a template of three lines in dark. */
    @Test
    @Config(qualifiers = COVER_DARK)
    fun threeLinesDark() {
        draw(stateWith(THREE_LINE_TEMPLATE, THREE_LINE_TEMPLATE.length))
        capture("three-lines-dark")
    }
}
