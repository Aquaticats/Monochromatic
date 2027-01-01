// Temporary picture capture of the feedback overlay, skipped unless MUSIC_PLAYER_FEEDBACK_SHOTS names the folder the
// pictures go to. The same file draws the hand-written overlay and the generated one on the conditions the report
// compares: light, dark, 100 and 200 percent text, narrow, wide and right to left, with one and two messages.

// What:     `package ...wiring` places this capture beside the other rendered tests.
// Why:      The cases draw the real player host and save its pixels for the old and new overlay comparison.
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
// Why:      The picture is the drawn pixels of the real host.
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

// What:     `import dev.monochromatic.musicplayer.*` brings in the host, queue and theme.
// Why:      The pictures are of the production screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, FeedbackHostState, playerTheme } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrashRecord
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.core.trashUndoMessage
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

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
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder the pictures go to, or unset to skip the capture. */
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_FEEDBACK_SHOTS"

/** Environment variable naming the file prefix, "old" or "new". */
private const val SHOTS_PREFIX_VARIABLE: String = "MUSIC_PLAYER_FEEDBACK_PREFIX"

/** Qualifiers of the folded cover in light. */
private const val COVER_LIGHT_QUALIFIERS: String = "w411dp-h891dp-xxhdpi"

/** Qualifiers of the folded cover in dark. */
private const val COVER_DARK_QUALIFIERS: String = "w411dp-h891dp-night-xxhdpi"

/** Qualifiers of a narrow phone in light. */
private const val NARROW_LIGHT_QUALIFIERS: String = "w320dp-h640dp-xhdpi"

/** Qualifiers of a narrow phone in dark. */
private const val NARROW_DARK_QUALIFIERS: String = "w320dp-h640dp-night-xhdpi"

/** Qualifiers of the unfolded inner panel in light. */
private const val WIDE_LIGHT_QUALIFIERS: String = "w851dp-h700dp-xxhdpi"

/** Qualifiers of the unfolded inner panel in dark. */
private const val WIDE_DARK_QUALIFIERS: String = "w851dp-h700dp-night-xxhdpi"

/** Fixed clock so a message never expires during the capture. */
private const val FROZEN_CLOCK_MS: Long = 0L

/** Time to let the 120 ms enter fade finish before the picture is taken. */
private const val SETTLE_MS: Long = 500L

// What:     `class FeedbackOverlayShotsTest` captures the overlay at the conditions the report compares.
// Why:      The old drawing and the generated one are pictured side by side in the same frames.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('feedback overlay pictures', () => { /* cases per condition */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT_QUALIFIERS)
class FeedbackOverlayShotsTest {
    /** Compose rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Output folder named by the environment, or null to skip. */
    private val folder: File? = System.getenv(SHOTS_FOLDER_VARIABLE)?.let { name ->
        File(name).apply { mkdirs() }
    }

    /** File name prefix of this run, "old" or "new". */
    private val prefix: String = System.getenv(SHOTS_PREFIX_VARIABLE) ?: "shot"

    // What:     `private fun inventRecord()` builds the Undo record shown in every picture.
    // Why:      The message text is the production wording for an invented song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { id: 'invented-trash', displayName: 'Track 03.mp3', ... };
    // ```
    /** One invented trash record for the Undo message. */
    private fun inventRecord(): TrashRecord = TrashRecord(
        id = "invented-trash",
        displayName = "Track 03.mp3",
        route = TrashRoute.SAF_DELETE_WITH_COPY_BACK,
        trackUri = "content://invented/alpha/3",
        treeUri = null,
        parentDocumentId = null,
        mimeType = "audio/mpeg",
        copyPath = null,
        sizeBytes = 0L,
    )

    // What:     `@Before fun resetState()` gives every case the same saved settings and idle sweep.
    // Why:      The pictures are compared with each other, so the page behind them must not change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // beforeEach(() => { saveTemplate(TRACK_ROWS, '$mi(ext)$'); resetSweep(); });
    // ```
    /** Saves the extension template and clears the sweep progress. */
    @Before
    fun resetState() {
        /** Application context the host reads saved templates through. */
        val context: android.content.Context = androidx.test.core.app.ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    // What:     `private fun draw(messageCount, fontScale, direction)` draws the real host with one or two messages.
    // Why:      The report compares both a single pill and a pill beside the error card in every condition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // render(<Provider scale direction><PlayerHost feedback={...} /></Provider>);
    // ```
    /** Draws the player host and shows one or two messages. */
    private fun draw(
        messageCount: Int,
        fontScale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
    ) {
        /** Controller over a fake engine with eight invented tracks. */
        val controller = PlayerController(ReportingAudioEngine())
        controller.openLibrary(alpha(count = 8))
        /** Frozen feedback queue so both messages stay for the picture. */
        val feedback = FeedbackHostState(clockMs = { FROZEN_CLOCK_MS })
        composeTestRule.setContent {
            /** Display density with the case's text scale. */
            val inherited: Density = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            feedback.showFeedback(trashUndoMessage(inventRecord()))
            if (messageCount == 2) {
                feedback.showFeedback(feedbackFolderOpenFailed())
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(SETTLE_MS)
        composeTestRule.waitForIdle()
    }

    // What:     `private fun capture(name)` writes the drawn window as one PNG.
    // Why:      The report compares the old and new pictures side by side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const image = await screen.capture(); writeFileSync(`${prefix}-${name}.png`, image);
    // ```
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

    /** Captures two messages on the folded cover in light at 100 percent text. */
    @Test
    fun twoLightPhone100() { draw(2); capture("2-light-phone-100") }

    /** Captures two messages on the folded cover in dark at 100 percent text. */
    @Test
    @Config(qualifiers = COVER_DARK_QUALIFIERS)
    fun twoDarkPhone100() { draw(2); capture("2-dark-phone-100") }

    /** Captures two messages on the folded cover in light at 200 percent text. */
    @Test
    fun twoLightPhone200() { draw(2, fontScale = 2f); capture("2-light-phone-200") }

    /** Captures two messages on the folded cover in dark at 200 percent text. */
    @Test
    @Config(qualifiers = COVER_DARK_QUALIFIERS)
    fun twoDarkPhone200() { draw(2, fontScale = 2f); capture("2-dark-phone-200") }

    /** Captures two messages on a narrow phone in light. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun twoLightNarrow() { draw(2); capture("2-light-narrow") }

    /** Captures two messages on a narrow phone in dark. */
    @Test
    @Config(qualifiers = NARROW_DARK_QUALIFIERS)
    fun twoDarkNarrow() { draw(2); capture("2-dark-narrow") }

    /** Captures two messages in the wide unfolded window in light. */
    @Test
    @Config(qualifiers = WIDE_LIGHT_QUALIFIERS)
    fun twoLightWide() { draw(2); capture("2-light-wide") }

    /** Captures two messages in the wide unfolded window in dark. */
    @Test
    @Config(qualifiers = WIDE_DARK_QUALIFIERS)
    fun twoDarkWide() { draw(2); capture("2-dark-wide") }

    /** Captures two messages in right-to-left reading in light. */
    @Test
    fun twoLightRightToLeft() { draw(2, direction = LayoutDirection.Rtl); capture("2-light-rtl") }

    /** Captures two messages in right-to-left reading in dark. */
    @Test
    @Config(qualifiers = COVER_DARK_QUALIFIERS)
    fun twoDarkRightToLeft() { draw(2, direction = LayoutDirection.Rtl); capture("2-dark-rtl") }

    /** Captures one message on the folded cover in light at 100 percent text. */
    @Test
    fun oneLightPhone100() { draw(1); capture("1-light-phone-100") }

    /** Captures one message on the folded cover in dark at 100 percent text. */
    @Test
    @Config(qualifiers = COVER_DARK_QUALIFIERS)
    fun oneDarkPhone100() { draw(1); capture("1-dark-phone-100") }

    /** Captures one message on the folded cover in light at 200 percent text. */
    @Test
    fun oneLightPhone200() { draw(1, fontScale = 2f); capture("1-light-phone-200") }

    /** Captures one message on the folded cover in dark at 200 percent text. */
    @Test
    @Config(qualifiers = COVER_DARK_QUALIFIERS)
    fun oneDarkPhone200() { draw(1, fontScale = 2f); capture("1-dark-phone-200") }

    /** Captures one message on a narrow phone in light. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun oneLightNarrow() { draw(1); capture("1-light-narrow") }

    /** Captures one message on a narrow phone in dark. */
    @Test
    @Config(qualifiers = NARROW_DARK_QUALIFIERS)
    fun oneDarkNarrow() { draw(1); capture("1-dark-narrow") }

    /** Captures one message in the wide unfolded window in light. */
    @Test
    @Config(qualifiers = WIDE_LIGHT_QUALIFIERS)
    fun oneLightWide() { draw(1); capture("1-light-wide") }

    /** Captures one message in the wide unfolded window in dark. */
    @Test
    @Config(qualifiers = WIDE_DARK_QUALIFIERS)
    fun oneDarkWide() { draw(1); capture("1-dark-wide") }

    /** Captures one message in right-to-left reading in light. */
    @Test
    fun oneLightRightToLeft() { draw(1, direction = LayoutDirection.Rtl); capture("1-light-rtl") }

    /** Captures one message in right-to-left reading in dark. */
    @Test
    @Config(qualifiers = COVER_DARK_QUALIFIERS)
    fun oneDarkRightToLeft() { draw(1, direction = LayoutDirection.Rtl); capture("1-dark-rtl") }
}
