// Checks that the four sizes chosen on the Text size page still grow with the system's own text curve on the song
// list, in the folder list and in the pane title, at 100, 130 and 200 percent text.

// What:     `package ...wiring` places this Robolectric Compose test beside the other rendered app tests.
// Why:      the song list, folder list and pane titles are the app's own Compose screens.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` and `android.content.res.Configuration` build a density at one text scale.
// Why:      Android's own text curve turns sp into dp through the context's font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from 'android/content';
// import type { Configuration } from 'android/content/res';
// ```
import android.content.Context
import android.content.res.Configuration

// What:     `import androidx.activity.ComponentActivity` hosts the real player host's Back handling.
// Why:      the real host runs in an activity, as the other wiring tests do.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android activity host for Compose rules
// ```
import androidx.activity.ComponentActivity

// What:     `import androidx.compose.foundation.layout.fillMaxSize` fills the test surface.
// Why:      the folder picker and pane title fill the window they are given.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.material3.Surface` paints the test window behind a screen.
// Why:      the folder picker is drawn on a plain Material surface.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Surface } from '@compose/material3';
// ```
import androidx.compose.material3.Surface

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the test density.
// Why:      a system text-size change arrives as a new density around the standing screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Modifier` sets the surface's fill.
// Why:      the test windows need a measured parent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.platform.LocalDensity` carries the density the screens draw in.
// Why:      the same density the app sees drives each screen's drawn sp sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.semantics.SemanticsActions` reads a drawn text's layout result.
// Why:      the test compares the drawn text size with Android's text curve.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.text.TextLayoutResult

// What:     `import androidx.compose.ui.unit.Density` and `sp` build the test density and base sizes.
// Why:      Android's own curve turns each base sp value into its drawn logical size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.sp

// What:     `import androidx.test.core.app.ApplicationProvider` gives the context the density is built from.
// Why:      the system text size lives in a context's configuration.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from '@androidx/test/core';
// ```
import androidx.test.core.app.ApplicationProvider

// What:     the app's real screens and players.
// Why:      the checks read what a listener sees on the real screens.
//
// In TS you'd write (pseudocode):
// ```ts
// import { folderPickerPane, playerHost, playerTheme, FeedbackHostState, PlayerController, ReportingAudioEngine } from '../index';
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.unfoldedFoldersHeader

// What: JUnit and Robolectric draw the screens on the host JVM.
// Why: the checks read real drawn text sizes under Android's text curve.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import kotlin.math.abs
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** System text scales the chosen sizes are checked at. */
private val CHOSEN_TEXT_SCALES: List<Float> = listOf(1.0f, 1.3f, 2.0f)

/** The app's default pane-title size in sp at 100 percent (`TextSizes.Default`). */
private const val PANE_TITLE_BASE_SP: Float = 22f

/** The app's default folder-name and track-title size in sp at 100 percent (`TextSizes.Default`). */
private const val LIST_NAME_BASE_SP: Float = 16f

/** Whole-pixel rounding allowance in logical pixels. */
private const val TOLERANCE_DP: Float = 0.75f

/** Four stored keys shared with the desktop session file (`TextSizeWiringTest`). */
private const val KEY_PANE_TITLE: String = "text_size_pane_title_px"
private const val KEY_GROUP_HEADING: String = "text_size_group_heading_px"
private const val KEY_FOLDER_NAME: String = "text_size_folder_name_px"
private const val KEY_TRACK_TITLE: String = "text_size_track_title_px"

/** Draws the app's handwritten screens at three system text scales and checks their chosen sizes. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class ChosenTextSizesFollowSystemScaleWiringTest {
    /** Compose test fixture hosting the real app host. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Controller over a fake engine. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Builds the density an Android window has at [scale] with the platform's own text curve. */
    private fun densityAt(scale: Float): Density {
        // Application context whose configuration the test copies.
        val base: Context = RuntimeEnvironment.getApplication()
        // Configuration carrying the wanted system text scale.
        val configuration = Configuration(base.resources.configuration).apply { fontScale = scale }
        // Context whose resources carry that configuration, which is what Activity's density reads.
        val configured = base.createConfigurationContext(configuration)
        return Density(configured)
    }

    /** Returns the logical pixels Android makes of [base] sp at [density]. */
    private fun scaled(density: Density, base: Float): Float =
        with(density) { base.sp.toDp().value }

    /** Reads the drawn logical size of the first text node matching [matcher]. */
    private fun drawnSizeOf(matcher: SemanticsMatcher): Float {
        // The matching drawn text node.
        val node = composeTestRule.onNode(matcher, useUnmergedTree = true).fetchSemanticsNode()
        // Layout results returned by the node's semantics action.
        val results = ArrayList<TextLayoutResult>()
        val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
            ?: error("the matched text has no text layout result")
        assertTrue("the matched text layout action ran", action.invoke(results))
        // Drawn style and density of the single result.
        val input = results.single().layoutInput
        return with(input.density) { input.style.fontSize.toDp().value }
    }

    /** Reads the drawn logical size of the title text inside the row whose one spoken name starts with [title]. */
    private fun drawnSizeOfTitle(title: String): Float {
        /** Measured layout of the drawn title text under that row. */
        val layout: TextLayoutResult = composeTestRule.drawnTextLayout("title-text", title)
        /** Drawn style and density of that title. */
        val input = layout.layoutInput
        return with(input.density) { input.style.fontSize.toDp().value }
    }

    /** Clears stored sizes so the chosen sizes are the app's defaults. */
    private fun clearStoredSizes() {
        // Application context whose settings file holds the four sizes.
        val context: Context = ApplicationProvider.getApplicationContext()
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit()
            .remove(KEY_PANE_TITLE).remove(KEY_GROUP_HEADING).remove(KEY_FOLDER_NAME).remove(KEY_TRACK_TITLE)
            .commit()
    }

    /** The song list's track title keeps its chosen size times the system's scale. */
    @Test
    fun songListNamesKeepTheirChosenSizeTimesTheSystemScale() {
        clearStoredSizes()
        controller.openLibrary(alpha(count = 8))
        // System text scale the standing host follows.
        val scale = mutableStateOf(CHOSEN_TEXT_SCALES.first())
        // Density at the current scale, replaced while the host stands.
        val density = mutableStateOf(densityAt(scale.value))
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides density.value) {
                playerTheme {
                    playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(timeoutMillis = 5000) {
            composeTestRule.rowsTitled(titleOf(0)) == 1
        }
        // Failures gathered over the three scales.
        val failures = mutableListOf<String>()
        for (nextScale in CHOSEN_TEXT_SCALES) {
            composeTestRule.runOnIdle {
                scale.value = nextScale
                density.value = densityAt(nextScale)
            }
            composeTestRule.waitForIdle()
            // Expected logical size of the chosen track-title size at this scale.
            val expected = scaled(densityAt(nextScale), LIST_NAME_BASE_SP)
            // Drawn logical size of the first track's title.
            val drawn = drawnSizeOfTitle(titleOf(0))
            if (abs(drawn - expected) > TOLERANCE_DP) {
                failures.add("track title at $nextScale: expected $expected dp, drew $drawn dp")
            }
        }
        assertTrue(failures.joinToString("\n"), failures.isEmpty())
    }

    /** The folder list's names keep their chosen size times the system's scale. */
    @Test
    fun folderListNamesKeepTheirChosenSizeTimesTheSystemScale() {
        clearStoredSizes()
        // System text scale the standing folder list follows.
        val scale = mutableStateOf(CHOSEN_TEXT_SCALES.first())
        // Density at the current scale, replaced while the list stands.
        val density = mutableStateOf(densityAt(scale.value))
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides density.value) {
                playerTheme {
                    Surface(modifier = Modifier.fillMaxSize()) {
                        folderPickerPane(
                            sections = railFor(listOf("Aster Vale")),
                            currentFolder = "Aster Vale",
                            onSelectFolder = { },
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // Failures gathered over the three scales.
        val failures = mutableListOf<String>()
        for (nextScale in CHOSEN_TEXT_SCALES) {
            composeTestRule.runOnIdle {
                scale.value = nextScale
                density.value = densityAt(nextScale)
            }
            composeTestRule.waitForIdle()
            // Expected logical size of the chosen folder-name size at this scale.
            val expected = scaled(densityAt(nextScale), LIST_NAME_BASE_SP)
            // Drawn logical size of the invented folder's name.
            val drawn = drawnSizeOf(androidx.compose.ui.test.hasText("Aster Vale"))
            if (abs(drawn - expected) > TOLERANCE_DP) {
                failures.add("folder name at $nextScale: expected $expected dp, drew $drawn dp")
            }
        }
        assertTrue(failures.joinToString("\n"), failures.isEmpty())
    }

    /** The pane title keeps its chosen size times the system's scale. */
    @Test
    fun paneTitleKeepsItsChosenSizeTimesTheSystemScale() {
        clearStoredSizes()
        // System text scale the standing title follows.
        val scale = mutableStateOf(CHOSEN_TEXT_SCALES.first())
        // Density at the current scale, replaced while the title stands.
        val density = mutableStateOf(densityAt(scale.value))
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides density.value) {
                playerTheme {
                    Surface(modifier = Modifier.fillMaxSize()) {
                        unfoldedFoldersHeader(title = libraryDisplayName(null), onOpen = { })
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // The heading of the unfolded folder pane carrying the pane title.
        val titleMatcher = SemanticsMatcher("pane title") { node ->
            // The title speaks its whole name; what it draws is cut in the middle where it must be (D226).
            node.config.getOrNull(SemanticsProperties.ContentDescription)?.contains(libraryDisplayName(null)) == true &&
                node.config.contains(SemanticsProperties.Heading)
        }
        composeTestRule.waitUntil(timeoutMillis = 5000) {
            composeTestRule.onAllNodes(titleMatcher, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
        }
        // Failures gathered over the three scales.
        val failures = mutableListOf<String>()
        for (nextScale in CHOSEN_TEXT_SCALES) {
            composeTestRule.runOnIdle {
                scale.value = nextScale
                density.value = densityAt(nextScale)
            }
            composeTestRule.waitForIdle()
            // Expected logical size of the chosen pane-title size at this scale.
            val expected = scaled(densityAt(nextScale), PANE_TITLE_BASE_SP)
            // Drawn logical size of the pane title.
            val drawn = drawnSizeOf(titleMatcher)
            if (abs(drawn - expected) > TOLERANCE_DP) {
                failures.add("pane title at $nextScale: expected $expected dp, drew $drawn dp")
            }
        }
        assertTrue(failures.joinToString("\n"), failures.isEmpty())
    }
}
