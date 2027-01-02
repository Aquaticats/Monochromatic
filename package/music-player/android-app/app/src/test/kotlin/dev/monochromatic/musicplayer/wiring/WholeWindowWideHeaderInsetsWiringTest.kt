// Wiring cases of the wide window's headers with system bars: the folder header, the song header, the Open button and
// the Search and Settings buttons stand on one line below the bars, the lists start below them, and no inset leaves
// every place as the desktop draws it.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases drive the real `playerHost` with the generated window switched on and dispatched window insets.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` gives the application context whose saved settings the host reads.
// Why:      The host reads the saved template before it draws the generated window.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from 'android/content';
// ```
import android.content.Context

// What:     `import android.view.View` names the composed view that receives the dispatched window insets.
// Why:      Dispatching insets to that view is how Android reports the bars and cutout to the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from 'android/view';
// ```
import android.view.View

// What:     `import androidx.compose.foundation.layout.Box` and `fillMaxSize` shape the tabletop window.
// Why:      The window must fill the 1280 by 800 dp tablet the case renders.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from 'compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the test density and text scale.
// Why:      A font scale of two renders the 200 percent text case on the same tablet.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from 'compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.ui.Modifier` assembles the window's fill modifier.
// Why:      The window fills the whole screen behind the bars.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from 'compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` provide the composition's density.
// Why:      The tablet density is two physical pixels per dp and the reading direction is left to right.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from 'compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView

// What:     `import androidx.compose.ui.test.*` brings in the rule, bounds readers and matchers.
// Why:      The cases compare the drawn places of the header controls and the lists below them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsMatcher, hasContentDescription, hasTestTag, hasText, junit4 } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.unit.Density` and `LayoutDirection` build the pinned composition values.
// Why:      Both the density and the text scale are chosen by each case.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.LayoutDirection

// What:     `import androidx.core.graphics.Insets` and `androidx.core.view.*` build and dispatch the invented insets.
// Why:      Android reports the status bar, camera cutout and navigation bar as window insets on the view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Insets, WindowInsetsCompat, ViewCompat } from 'androidx/core';
// ```
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

// What:     `import androidx.test.core.app.ApplicationProvider` gives the application context for saved settings.
// Why:      The host reads the template from the process's session store before drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from 'androidx/test/core';
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.*` brings in the host, its theme and the fake controller pieces.
// Why:      The cases render the production host rather than a stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState, PlayerController, ReportingAudioEngine, SessionStore, core, playerHost, playerTheme, wholeWindowFromSlintIsOn } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.wholeWindowFromSlintIsOn

// What:     `import org.junit.*` supplies assertions, lifecycle hooks and the test runner.
// Why:      Each case switches the generated window on before it and off after it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach, beforeEach, expect, test } from 'test';
// ```
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifier of the 1280 by 800 dp tablet at 320 dpi, so one dp is two physical pixels. */
private const val WIDE_TABLET: String = "w1280dp-h800dp-320dpi"

/** Density of the tablet in physical pixels per dp, from WIDE_TABLET above. */
private const val TABLET_DENSITY: Float = 2f

/** Invented status bar height in dp. */
private const val STATUS_BAR_DP: Int = 26

/** Invented camera cutout depth in dp, deeper than the status bar. */
private const val CUTOUT_TOP_DP: Int = 40

/** Invented navigation bar height in dp. */
private const val NAV_BAR_DP: Int = 24

/** Slack in dp for an edge rounded to a whole pixel; a pixel is half a dp here. */
private const val EDGE_SLACK_DP: Float = 0.75f

/** Slack in dp between the vertical centres of two controls that stand on one line. */
private const val LINE_SLACK_DP: Float = 1.5f

/** System text scale of the 200 percent text case. */
private const val DOUBLE_TEXT_SCALE: Float = 2f

/** Name the invented library reports above the folder list. */
private const val LIBRARY_TITLE: String = "Invented songs"

/** First letter and name of the one invented folder `Alpha`, so the rail, the names and the songs all show. */
private const val FIRST_LETTER: String = "A"
private const val FIRST_FOLDER: String = "Alpha"

/** Renders the generated wide window on a tablet with invented bars and a camera cutout. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = WIDE_TABLET)
class WholeWindowWideHeaderInsetsWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a reporting engine, so no audio device is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** View of the composition that receives the dispatched window insets. */
    private lateinit var view: View

    /** Switches the host to the generated window and opens an invented library. */
    @Before
    fun useTheGeneratedWindow() {
        wholeWindowFromSlintIsOn = true
        /** Application context that holds the saved settings. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        controller.openLibrary(alpha(count = 8))
    }

    /** Restores the default switch and closes the search service a case may have started. */
    @After
    fun leaveTheGeneratedWindow() {
        wholeWindowFromSlintIsOn = false
        controller.searchHost?.close()
        controller.searchHost = null
    }

    /** Shows the real player host on the tablet at [fontScale] text size. */
    private fun showWindow(fontScale: Float = 1f) {
        composeTestRule.setContent {
            view = LocalView.current
            CompositionLocalProvider(
                LocalDensity provides Density(density = TABLET_DENSITY, fontScale = fontScale),
                LocalLayoutDirection provides LayoutDirection.Ltr,
            ) {
                playerTheme {
                    Box(modifier = Modifier.fillMaxSize()) {
                        playerHost(
                            controller = controller,
                            feedback = FeedbackHostState(),
                            onChooseFolder = { },
                            libraryName = LIBRARY_TITLE,
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Dispatches invented status bar, camera cutout and navigation bar insets to the composed view. */
    private fun dispatchBars() {
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view,
                WindowInsetsCompat.Builder()
                    .setInsets(
                        WindowInsetsCompat.Type.statusBars(),
                        Insets.of(0, (STATUS_BAR_DP * TABLET_DENSITY).toInt(), 0, 0),
                    )
                    .setInsets(
                        WindowInsetsCompat.Type.displayCutout(),
                        Insets.of(0, (CUTOUT_TOP_DP * TABLET_DENSITY).toInt(), 0, 0),
                    )
                    .setInsets(
                        WindowInsetsCompat.Type.navigationBars(),
                        Insets.of(0, 0, 0, (NAV_BAR_DP * TABLET_DENSITY).toInt()),
                    )
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Bounds in dp of the first placed node matching [matcher]. */
    private fun placedBounds(matcher: SemanticsMatcher): DpRect {
        /** First placed semantics node that matches, which skips copies in a hidden layout. */
        val node = composeTestRule.onAllNodes(matcher, useUnmergedTree = true)
            .fetchSemanticsNodes()
            .firstOrNull { found -> found.layoutInfo.isPlaced }
            ?: error("no placed node matches $matcher")
        return composeTestRule.boundsInDp(node)
    }

    /** Bounds in dp of the first placed song row whose spoken name holds [text]. */
    private fun firstSongRowBounds(text: String): DpRect {
        /** First placed row node named by its spoken title. */
        val row = composeTestRule.onAllNodes(rowNamed(text))
            .fetchSemanticsNodes().firstOrNull { found -> found.layoutInfo.isPlaced }
            ?: error("no placed song row named $text")
        return composeTestRule.boundsInDp(row)
    }

    /** Vertical centre in dp of [bounds]. */
    private fun centreOf(bounds: DpRect): Float = (bounds.top.value + bounds.bottom.value) / 2f

    /**
     * Asserts the header controls stand on one line below the bars and the lists start below them.
     *
     * @param fontScale system text scale of the composition
     * @param withBars true to dispatch status bar, camera cutout and navigation bar insets
     */
    private fun assertOneLineAboveTheLists(fontScale: Float, withBars: Boolean) {
        showWindow(fontScale = fontScale)
        if (withBars) {
            dispatchBars()
        }
        /** Top inset the composition receives from the deeper cutout, or zero without bars. */
        val safeTopDp: Float = if (withBars) CUTOUT_TOP_DP.toFloat() else 0f
        /** Drawn cells of the two pane headers. */
        val leftHeader: DpRect = placedBounds(hasTestTag("unfolded-folders-header"))
        val rightHeader: DpRect = placedBounds(hasTestTag("unfolded-track-header"))
        /** Bottom edge of the header row in dp, from the left header cell. */
        val headerBottomEdge: Float = leftHeader.bottom.value
        assertTrue(
            "the pane headers end at ${leftHeader.bottom.value} and ${rightHeader.bottom.value} dp, not on one line",
            kotlin.math.abs(leftHeader.bottom.value - rightHeader.bottom.value) <= EDGE_SLACK_DP,
        )
        /** Drawn places of the header controls, each named as the listener meets it. */
        val headerPlaces: Map<String, DpRect> = mapOf(
            "folder header title" to placedBounds(hasTestTag("title-text")),
            "song header title" to placedBounds(hasTestTag("pane-title")),
            "Open folder button" to placedBounds(hasTestTag("open-pill")),
            "Search button" to placedBounds(hasContentDescription("Search music")),
            "Settings button" to placedBounds(hasContentDescription("Settings")),
        )
        /** Vertical centres of the header controls in dp. */
        val centres: Map<String, Float> = headerPlaces.mapValues { (_, bounds) -> centreOf(bounds) }
        /** Highest and lowest centre among the header controls. */
        val lowest: Float = centres.values.min()
        val highest: Float = centres.values.max()
        assertTrue(
            "the header controls do not stand on one line: centres $centres",
            highest - lowest <= LINE_SLACK_DP,
        )
        for ((name, bounds) in headerPlaces) {
            assertTrue(
                "$name starts at ${bounds.top.value} dp, inside the top inset of $safeTopDp dp",
                bounds.top.value >= safeTopDp - EDGE_SLACK_DP,
            )
            assertTrue(
                "$name ends at ${bounds.bottom.value} dp, past the header bottom at $headerBottomEdge dp",
                bounds.bottom.value <= headerBottomEdge + EDGE_SLACK_DP,
            )
        }
        /** Vertical centre the header row gives its controls: halfway between the inset and its bottom. */
        val expectedCentre: Float = safeTopDp + (headerBottomEdge - safeTopDp) / 2f
        assertTrue(
            "the header controls are centred at $centres dp, not in the row from $safeTopDp to $headerBottomEdge dp",
            kotlin.math.abs((highest + lowest) / 2f - expectedCentre) <= LINE_SLACK_DP,
        )
        /** Drawn places of the first letter, the first folder name and the first song row. */
        val firstLetterPlace: DpRect = placedBounds(hasTestTag("heading-label") and hasText(FIRST_LETTER))
        val firstFolderPlace: DpRect = placedBounds(hasTestTag("name-label") and hasText(FIRST_FOLDER))
        val firstSongPlace: DpRect = firstSongRowBounds(titleOf(0))
        assertTrue(
            "the first song starts at ${firstSongPlace.top.value} dp, over the header bottom at $headerBottomEdge dp",
            firstSongPlace.top.value >= headerBottomEdge - EDGE_SLACK_DP,
        )
        assertTrue(
            "the first song starts at ${firstSongPlace.top.value} dp, away from the header bottom at $headerBottomEdge dp",
            firstSongPlace.top.value <= headerBottomEdge + EDGE_SLACK_DP,
        )
        for ((name, place) in mapOf(
            "first letter" to firstLetterPlace,
            "first folder name" to firstFolderPlace,
        )) {
            assertTrue(
                "$name starts at ${place.top.value} dp, above the top of the lists at ${firstSongPlace.top.value} dp",
                place.top.value >= firstSongPlace.top.value - EDGE_SLACK_DP,
            )
        }
    }

    /** With a status bar, camera cutout and navigation bar, the wide headers stand on one line and the lists start
     * below them. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theWideHeadersStandOnOneLineBelowTheBarsAndListsStartBelowThem() {
        assertOneLineAboveTheLists(fontScale = 1f, withBars = true)
    }

    /** The same strict line holds at 200 percent text, where the header row grows with the titles. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theWideHeadersStandOnOneLineAtDoubleTextSize() {
        assertOneLineAboveTheLists(fontScale = DOUBLE_TEXT_SCALE, withBars = true)
    }

    /** Without insets, as on the desktop, the headers stay on one line at the top and the lists stay below them. */
    @Test(timeout = CASE_LIMIT_MS)
    fun withoutInsetsTheWideHeadersAndListsKeepTheirPlaces() {
        assertOneLineAboveTheLists(fontScale = 1f, withBars = false)
    }
}
