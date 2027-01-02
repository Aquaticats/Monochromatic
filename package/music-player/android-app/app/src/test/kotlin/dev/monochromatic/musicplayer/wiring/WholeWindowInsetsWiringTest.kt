// Wiring cases of the generated whole window's clearances: the system bars, a camera cutout and the on-screen
// keyboard stay clear of what a listener presses, and the window's canvas still fills behind them.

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
// Why:      Dispatching insets to that view is how Android reports the bars and the keyboard to the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from 'android/view';
// ```
import android.view.View

// What:     `import androidx.compose.foundation.background` paints a loud test backdrop behind the app window.
// Why:      A pixel of that backdrop showing under a bar proves the window's canvas was cut off there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from 'compose/foundation';
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize


// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the test density and direction.
// Why:      One physical pixel per dp makes every measured bound read directly in dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from 'compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.ui.Modifier` assembles the backdrop and size modifiers.
// Why:      The backdrop fills the window behind the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from 'compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.graphics.Color` and `toArgb` name the backdrop color and read pixels by value.
// Why:      A pixel equal to the backdrop means the app's canvas did not cover it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from 'compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap

// What:     `import androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` provide the composition's density.
// Why:      The test pins density one and left-to-right so the bounds are whole dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from 'compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView

// What:     `import androidx.compose.ui.test.*` brings in the rule, bounds readers, clicks and pixel capture.
// Why:      The cases assert what a listener can touch and what the window draws behind the bars.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage, createComposeRule, getUnclippedBoundsInRoot, onNodeWithContentDescription, onRoot } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick

// What:     `import androidx.compose.ui.unit.Density` and `LayoutDirection` build the pinned composition values.
// Why:      Bounds are compared in dp at density one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp

// What:     `import androidx.core.graphics.Insets` and `androidx.core.view.*` build and dispatch the invented insets.
// Why:      Android reports the status bar, navigation bar, camera cutout and keyboard as window insets on the view.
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
// import { FeedbackHostState, PlayerController, ReportingAudioEngine, SessionStore, playerHost, playerTheme, wholeWindowFromSlintIsOn } from 'dev.monochromatic.musicplayer';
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
// Why:      The switch turns on before each case and off after it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach, beforeEach, expect, test } from 'test';
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifier of a tall phone at one physical pixel per dp, so one pixel is one dp. */
private const val TALL_PHONE: String = "w411dp-h891dp-mdpi"

/** Qualifier of a lying wide phone at one physical pixel per dp. */
private const val LYING_WIDE: String = "w851dp-h411dp-mdpi"

/** Qualifier of a lying tablet at one physical pixel per dp, tall enough for both panes above the keyboard. */
private const val LYING_TABLET: String = "w1280dp-h800dp-mdpi"

/** Height of the lying tablet's window in dp, from LYING_TABLET. */
private const val LYING_TABLET_HEIGHT_DP: Int = 800

/** Invented status bar height in pixels. */
private const val STATUS_BAR_PX: Int = 30

/** Invented camera cutout height in pixels, taller than the status bar. */
private const val CUTOUT_TOP_PX: Int = 80

/** Invented camera cutout width at the left side in a lying window. */
private const val CUTOUT_LEFT_PX: Int = 24

/** Invented navigation bar height in pixels. */
private const val NAV_BAR_PX: Int = 48

/** Invented on-screen keyboard height in pixels. */
private const val KEYBOARD_PX: Int = 300

/** Slack in dp for an edge rounded to a whole pixel; a pixel is a dp here. */
private const val EDGE_SLACK_DP: Float = 1f

/** Renders the generated whole window with invented bars, camera and keyboard insets. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = TALL_PHONE)
class WholeWindowInsetsWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a reporting engine, so no audio device is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** View of the composition that receives the dispatched window insets. */
    private lateinit var view: View

    /** Switches the host to the generated window and saves the template its rows read. */
    @Before
    fun useTheGeneratedWindow() {
        wholeWindowFromSlintIsOn = true
        /** Application context that holds the saved settings. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        controller.openLibrary(alpha(count = 8))
    }

    /** Restores the default switch and closes the search service a case may have started. */
    @After
    fun leaveTheGeneratedWindow() {
        wholeWindowFromSlintIsOn = false
        controller.searchHost?.close()
        controller.searchHost = null
    }

    /** Shows the real player host over a loud red backdrop so a missing window canvas shows as red. */
    private fun showWindow() {
        composeTestRule.setContent {
            view = LocalView.current
            CompositionLocalProvider(
                LocalDensity provides Density(density = 1f, fontScale = 1f),
                LocalLayoutDirection provides LayoutDirection.Ltr,
            ) {
                playerTheme {
                    Box(modifier = Modifier.fillMaxSize().background(color = Color.Red)) {
                        playerHost(
                            controller = controller,
                            feedback = FeedbackHostState(),
                            onChooseFolder = { },
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Dispatches invented window insets to the composed view and waits for the window to settle. */
    private fun dispatch(
        statusBarPx: Int = 0,
        cutoutTopPx: Int = 0,
        cutoutLeftPx: Int = 0,
        navigationBarPx: Int = 0,
        keyboardPx: Int = 0,
    ) {
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, statusBarPx, 0, 0))
                    .setInsets(
                        WindowInsetsCompat.Type.displayCutout(),
                        Insets.of(cutoutLeftPx, cutoutTopPx, 0, 0),
                    )
                    .setInsets(WindowInsetsCompat.Type.navigationBars(), Insets.of(0, 0, 0, navigationBarPx))
                    .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, keyboardPx))
                    .setVisible(WindowInsetsCompat.Type.ime(), keyboardPx > 0)
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Top edge in dp of the one placed node with content description [name]. */
    private fun topOf(name: String): Float =
        composeTestRule.onNodeWithContentDescription(name, useUnmergedTree = true)
            .getUnclippedBoundsInRoot().top.value

    /** Top edge in dp of the folder trigger, which says "Folder: " before the name of the folder on screen. */
    private fun topOfFolderTrigger(): Float = composeTestRule
        .onNode(hasContentDescription("Folder: ", substring = true), useUnmergedTree = true)
        .getUnclippedBoundsInRoot().top.value

    /** Bottom edge in dp of the one node with test tag [tag]. */
    private fun bottomOfTag(tag: String): Float =
        composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot().bottom.value

    /** Top edge in dp of the first node with test tag [tag]. */
    private fun topOfTag(tag: String): Float =
        composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot().top.value

    /** Top edge in dp of the first node showing [text]. */
    private fun topOfText(text: String): Float =
        composeTestRule.onAllNodesWithText(text, useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot().top.value

    /** Left edge in dp of the first node showing [text]. */
    private fun leftOfText(text: String): Float =
        composeTestRule.onAllNodesWithText(text, useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot().left.value

    /** ARGB of the window pixel at ([x], [y]) in dp at this density. */
    private fun pixel(x: Int, y: Int): Int =
        composeTestRule.onRoot().captureToImage().toPixelMap()[x, y].toArgb()

    /** The folded cover's header clears the status bar and camera, its deck clears the navigation bar, and its canvas
     * fills behind all of them. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFoldedCoverClearsTheBarsCameraAndKeyboardAreaAndFillsBehindThem() {
        showWindow()
        dispatch(
            statusBarPx = STATUS_BAR_PX,
            cutoutTopPx = CUTOUT_TOP_PX,
            navigationBarPx = NAV_BAR_PX,
        )
        assertTrue(
            "the folder trigger starts at ${topOfFolderTrigger()} dp, not below the camera at $CUTOUT_TOP_PX dp",
            topOfFolderTrigger() >= CUTOUT_TOP_PX - EDGE_SLACK_DP,
        )
        assertTrue(
            "Settings starts at ${topOf("Settings")} dp, not below the camera at $CUTOUT_TOP_PX dp",
            topOf("Settings") >= CUTOUT_TOP_PX - EDGE_SLACK_DP,
        )
        /** Bottom edge of the first mode segment in dp. */
        val segmentBottom: Float = composeTestRule
            .onNodeWithContentDescription("Play in order", useUnmergedTree = true)
            .getUnclippedBoundsInRoot().bottom.value
        assertTrue(
            "the mode control ends at $segmentBottom dp, not above the navigation bar at ${TALL_PHONE_HEIGHT_DP - NAV_BAR_PX} dp",
            segmentBottom <= TALL_PHONE_HEIGHT_DP - NAV_BAR_PX + EDGE_SLACK_DP,
        )
        assertTrue(
            "the canvas fills behind the status bar: pixel=${pixel(4, 4).toString(16)}",
            pixel(4, 4) != Color.Red.toArgb(),
        )
        assertTrue(
            "the canvas fills behind the navigation bar: pixel=${pixel(4, TALL_PHONE_HEIGHT_DP - 4).toString(16)}",
            pixel(4, TALL_PHONE_HEIGHT_DP - 4) != Color.Red.toArgb(),
        )
    }

    /** On two lying panes the Settings page keeps clear of the top cutout, the side cutout and the bottom bar, and the
     * window canvas still fills behind them. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = LYING_WIDE)
    fun theUnfoldedPanesClearTheCutoutsAndBarOnALyingWindow() {
        showWindow()
        composeTestRule.onNodeWithContentDescription("Settings", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        /** Height of the lying window in dp. */
        val heightDp: Float = 411f
        dispatch(
            statusBarPx = STATUS_BAR_PX,
            cutoutTopPx = CUTOUT_TOP_PX,
            cutoutLeftPx = CUTOUT_LEFT_PX,
            navigationBarPx = NAV_BAR_PX,
        )
        assertTrue(
            "the Settings title starts at ${topOfText("Settings")} dp, not below the camera at $CUTOUT_TOP_PX dp",
            topOfText("Settings") >= CUTOUT_TOP_PX - EDGE_SLACK_DP,
        )
        assertTrue(
            "the Track rows row starts at ${leftOfText("Track rows")} dp, not inside the left cutout at $CUTOUT_LEFT_PX dp",
            leftOfText("Track rows") >= CUTOUT_LEFT_PX - EDGE_SLACK_DP,
        )
        assertTrue(
            "the canvas fills behind the status bar: pixel=${pixel(4, 4).toString(16)}",
            pixel(4, 4) != Color.Red.toArgb(),
        )
        assertTrue(
            "the canvas fills behind the navigation bar: pixel=${pixel(4, heightDp.toInt() - 4).toString(16)}",
            pixel(4, heightDp.toInt() - 4) != Color.Red.toArgb(),
        )
    }

    /** The Search page's empty prompt stays above the on-screen keyboard and below the status bar, and the canvas fills
     * behind the keyboard. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSearchPageClearsTheStatusBarAndKeyboard() {
        showWindow()
        composeTestRule.onNodeWithContentDescription("Search music", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        dispatch(statusBarPx = STATUS_BAR_PX, keyboardPx = KEYBOARD_PX)
        /** Bottom edge in dp of the prompt's support line. */
        val detailBottom: Float = bottomOfTag("status-detail-text")
        assertTrue(
            "the prompt ends at $detailBottom dp, below the keyboard top at ${TALL_PHONE_HEIGHT_DP - KEYBOARD_PX} dp",
            detailBottom <= TALL_PHONE_HEIGHT_DP - KEYBOARD_PX + EDGE_SLACK_DP,
        )
        assertTrue(
            "the prompt starts at ${topOfTag("status-title-text")} dp, below the status bar at $STATUS_BAR_PX dp",
            topOfTag("status-title-text") >= STATUS_BAR_PX - EDGE_SLACK_DP,
        )
        assertTrue(
            "the canvas fills behind the keyboard: pixel=${pixel(4, TALL_PHONE_HEIGHT_DP - 4).toString(16)}",
            pixel(4, TALL_PHONE_HEIGHT_DP - 4) != Color.Red.toArgb(),
        )
    }

    /** In the wide window Search reaches down to the keyboard. The keyboard covers the navigation bar, so the page keeps
     * no second room for that bar; the room would cut the prompt and the last results. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = LYING_TABLET)
    fun theWideSearchPageReachesTheKeyboard() {
        showWindow()
        composeTestRule.onNodeWithContentDescription("Search music", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        dispatch(statusBarPx = STATUS_BAR_PX, navigationBarPx = NAV_BAR_PX, keyboardPx = KEYBOARD_PX)
        assertEquals(
            "foot of the page above the keyboard",
            (LYING_TABLET_HEIGHT_DP - KEYBOARD_PX).toFloat(),
            bottomOfTag("status-scroll"),
            EDGE_SLACK_DP,
        )
        dispatch(statusBarPx = STATUS_BAR_PX, navigationBarPx = NAV_BAR_PX)
        assertEquals(
            "foot of the page above the navigation bar, without a keyboard",
            (LYING_TABLET_HEIGHT_DP - NAV_BAR_PX).toFloat(),
            bottomOfTag("status-scroll"),
            EDGE_SLACK_DP,
        )
    }
}

/** Height of the tall phone's window in dp, from TALL_PHONE above. */
private const val TALL_PHONE_HEIGHT_DP: Int = 891
