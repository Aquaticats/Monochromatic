// Wiring cases of the open page titles of a wide Settings window (D226): with a status bar inset, every page's title
// stands whole and on the same line as the word Settings in the list pane, at normal and at doubled text, and without
// insets the titles keep the place the desktop gives them.

// What:     `package dev.monochromatic.musicplayer.wiring` groups the Robolectric Compose tests, which share the
//           fixtures of this package.
// Why:      The cases drive the real `playerHost` with the generated window and dispatched window insets, as a listener
//           meets it.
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
// Why:      Dispatching insets to that view is how Android reports the status bar to the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from 'android/view';
// ```
import android.view.View

// What:     `import androidx.compose.foundation.layout.fillMaxSize` makes the player host fill the test window.
// Why:      The generated window reads the offered size, so the host must fill the test window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from 'compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the test font scale and reading
//           direction.
// Why:      The doubled-text case sets the system text scale the way Android does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from 'compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.ui.Modifier` assembles the size modifier of the host.
// Why:      The host fills the window the test gives it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from 'compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.platform.LocalDensity` reads and replaces the composition's pixel density and
//           font scale.
// Why:      The test pins the tablet's density and sets doubled text through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from 'compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.LocalLayoutDirection` pins left-to-right reading.
// Why:      Both panes keep their order in the test whatever the host's locale is.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalLayoutDirection } from 'compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import androidx.compose.ui.platform.LocalView` names the view the test dispatches window insets to.
// Why:      WindowInsetsCompat delivers the invented status bar through that view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalView } from 'compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalView

// What:     `import androidx.compose.ui.semantics.SemanticsNode` is one drawn node of the semantics tree.
// Why:      Its clipped bounds in root pixels tell where the title is drawn and what cuts it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsNode } from 'compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsNode

// What:     `import androidx.compose.ui.semantics.SemanticsMatcher` builds the matcher for a heading text.
// Why:      A page title is the unique heading carrying its words, apart from the row that opens it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsMatcher } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.SemanticsMatcher

// What:     `import androidx.compose.ui.semantics.SemanticsProperties` reads the heading property of a node.
// Why:      The title is drawn as a heading and the Settings row that opens the page is not.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties } from 'compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsProperties

// What:     `import androidx.compose.ui.test.hasClickAction` finds a Settings row as the listener can press it.
// Why:      Each page opens through a real press on its row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasClickAction } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.hasClickAction

// What:     `import androidx.compose.ui.test.hasContentDescription` finds a Settings row by the words a screen
//           reader reads for it.
// Why:      The rows are buttons named by their labels, not nodes showing drawn text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasContentDescription } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.hasContentDescription

// What:     `import androidx.compose.ui.test.hasText` finds a drawn text node by its words.
// Why:      The title is located by the words it draws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasText } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.hasText

// What:     `import androidx.compose.ui.test.onAllNodesWithText` waits for the loading words to leave.
// Why:      The notice read finishes only after the test completes its gate.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onAllNodesWithText } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.onAllNodesWithText

// What:     `import androidx.compose.ui.test.onRoot` reads the whole drawn window picture.
// Why:      The Licenses title's pixels are read from that picture before and after loading.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onRoot } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.onRoot

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` runs each case in an empty activity.
// Why:      The real player host is rendered through Compose under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from 'compose/ui/test/junit4';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.test.onNodeWithContentDescription` presses the Settings button by its spoken
//           name.
// Why:      The listener opens Settings from the top bar's Settings button.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithContentDescription } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.onNodeWithContentDescription

// What:     `import androidx.compose.ui.test.performClick` presses a node the way a finger does.
// Why:      The cases open Settings and each page by real presses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { performClick } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.performClick

// What:     `import androidx.compose.ui.test.captureToImage` takes the drawn window picture of a case.
// Why:      The cases compare the title region's pixels before and after the loading cover leaves.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage

// What:     `import androidx.compose.ui.graphics.toArgb` turns a drawn pixel into one comparable integer.
// Why:      The title region is compared pixel by pixel before and after the Licenses loading cover leaves.
//
// In TS you'd write (pseudocode):
// ```ts
// import { toArgb } from 'compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.toArgb

// What:     `import androidx.compose.ui.graphics.toPixelMap` reads the drawn picture as a grid of pixels.
// Why:      Only the drawn picture shows whether the loading cover paints over the title's lower part.
//
// In TS you'd write (pseudocode):
// ```ts
// import { toPixelMap } from 'compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.toPixelMap

// What:     `import androidx.compose.ui.test.performScrollTo` scrolls the Settings list to a row below the fold.
// Why:      The Licenses row stands at the foot of the list and may need scrolling at doubled text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { performScrollTo } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.performScrollTo

// What:     `import androidx.compose.ui.test.getUnclippedBoundsInRoot` reads the place the layout gave a node before
//           any clipping.
// Why:      Comparing it with the clipped bounds tells whether a parent cuts the title off.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getUnclippedBoundsInRoot } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot

// What:     `import androidx.compose.ui.unit.Density` builds the pinned pixel density and font scale.
// Why:      The doubled-text case must give the composition a font scale of two at the tablet's density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density

// What:     `import androidx.compose.ui.unit.DpRect` is a rectangle measured in device-independent pixels.
// Why:      Both the clipped and the unclipped place are compared in dp, as viewport measures.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { DpRect } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.DpRect

// What:     `import androidx.compose.ui.unit.LayoutDirection` pins left-to-right reading.
// Why:      The two panes keep their order whatever the host locale is.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutDirection } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.LayoutDirection

// What:     `import androidx.compose.ui.test.SemanticsNodeInteraction` is one matched node a case can measure.
// Why:      The title and Settings nodes are fetched once and both rectangles are read from them.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsNodeInteraction } from 'compose/ui/test';
// ```
import androidx.compose.ui.test.SemanticsNodeInteraction

// What:     `import androidx.core.graphics.Insets` builds the invented status bar size.
// Why:      Android reports the status bar as a window inset of the view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Insets } from 'androidx/core/graphics';
// ```
import androidx.core.graphics.Insets

// What:     `import androidx.core.view.ViewCompat` dispatches the invented insets to the composed view.
// Why:      This is the path Android's real insets take.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ViewCompat } from 'androidx/core/view';
// ```
import androidx.core.view.ViewCompat

// What:     `import androidx.core.view.WindowInsetsCompat` names the status-bar inset type the test dispatches.
// Why:      The window reads the inset from WindowInsetsCompat, as on a real device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WindowInsetsCompat } from 'androidx/core/view';
// ```
import androidx.core.view.WindowInsetsCompat

// What:     `import androidx.test.core.app.ApplicationProvider` gives the application context for saved settings.
// Why:      The host reads the template from the process's session store before drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from 'androidx/test/core';
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.FeedbackHostState` is the message queue the host draws.
// Why:      The host needs one, and the cases show no message.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.FeedbackHostState

// What:     `import dev.monochromatic.musicplayer.PlayerController` is the real host controller.
// Why:      The cases render the production host rather than a stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlayerController } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.PlayerController

// What:     `import dev.monochromatic.musicplayer.ReportingAudioEngine` is the stand-in engine the controller drives.
// Why:      No audio device or native library is involved.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReportingAudioEngine } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.ReportingAudioEngine

// What:     `import dev.monochromatic.musicplayer.SessionStore` writes the templates the Settings rows list.
// Why:      The rows show the saved template lines before Settings opens.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SessionStore } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.SessionStore

// What:     `import dev.monochromatic.musicplayer.core.LICENSES_LOADING_TEXT` names the words drawn while the notices
//           are still read.
// Why:      The test waits until those words leave after the notice read is let through.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LICENSES_LOADING_TEXT } from 'dev.monochromatic.musicplayer/core';
// ```
import dev.monochromatic.musicplayer.core.LICENSES_LOADING_TEXT

// What:     `import dev.monochromatic.musicplayer.core.TemplateKind` names the two template rows.
// Why:      The case saves one template's text before the list is drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TemplateKind } from 'dev.monochromatic.musicplayer/core';
// ```
import dev.monochromatic.musicplayer.core.TemplateKind

// What:     `import dev.monochromatic.musicplayer.playerHost` draws the real player host.
// Why:      The cases check what a listener sees in the production host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.playerHost

// What:     `import dev.monochromatic.musicplayer.playerTheme` wraps the host in the app's theme.
// Why:      The generated window reads its colors and text roles from the theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerTheme } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.playerTheme

// What:     `import dev.monochromatic.musicplayer.wholeWindowFromSlintIsOn` switches the host to the generated window.
// Why:      Every case checks the window the desktop's Slint files draw.
//
// In TS you'd write (pseudocode):
// ```ts
// import { wholeWindowFromSlintIsOn } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.wholeWindowFromSlintIsOn

// What:     `import kotlinx.coroutines.CompletableDeferred` holds the Licenses notice read open until the test
//           releases it.
// Why:      The loading cover must be on the picture while the title's whole drawn pixels are checked.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompletableDeferred } from 'kotlinx/coroutines';
// ```
import kotlinx.coroutines.CompletableDeferred

// What:     `import kotlin.math.roundToInt` rounds a measured dp edge to a picture pixel.
// Why:      The title's whole box is converted to the picture grid before its pixels are read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { roundToInt } from 'kotlin/math';
// ```
import kotlin.math.roundToInt

// What:     `import org.junit.After` registers the hook that restores the window switch.
// Why:      Other cases in the same process read the shared switch.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach } from 'test';
// ```
import org.junit.After

// What:     `import org.junit.Assert.assertTrue` fails a case with a message naming the measured place.
// Why:      The failure must state where each title was drawn and why that place fails.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from 'test';
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Before` registers the hook that saves the template and opens a library.
// Why:      The Settings list and the template pane read a saved template and a non-empty library.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from 'test';
// ```
import org.junit.Before

// What:     `import org.junit.Rule` hosts the compose test rule.
// Why:      Each case renders the host through the same rule.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rule } from 'junit';
// ```
import org.junit.Rule

// What:     `import org.junit.Test` marks one rendered case.
// Why:      Each case is a rendered check of what a listener meets.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from 'test';
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` and `org.robolectric.RobolectricTestRunner` run the cases under
//           Robolectric's Android environment.
// Why:      The app's Android window insets and Compose drawing are needed to render the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runWith } from 'junit';
// import { RobolectricTestRunner } from 'robolectric';
// ```
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.annotation.Config` selects the tablet screen and its density.
// Why:      The cases stand on the 1280 by 800 dp tablet at 320 dpi the review measured.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Config } from 'robolectric/annotation';
// ```
import org.robolectric.annotation.Config

// What:     `import org.robolectric.annotation.GraphicsMode` turns on real native drawing.
// Why:      The drawn bounds come from the real layout and text measurement.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GraphicsMode } from 'robolectric/annotation';
// ```
import org.robolectric.annotation.GraphicsMode

// What:     `private const val TABLET_QUALIFIER` is the review's tablet: 1280 by 800 dp at 320 dpi (density two).
// Why:      The places the review measured belong to that screen, and the status bar is 26 dp there.
//
// In TS you'd write (pseudocode):
// ```ts
// const TABLET_QUALIFIER = "w1280dp-h800dp-xhdpi";
// ```
private const val TABLET_QUALIFIER: String = "w1280dp-h800dp-xhdpi"

// What:     `private const val STATUS_BAR_DP` is the tablet's status bar height in dp.
// Why:      The brief's status bar is 26 dp on that tablet.
//
// In TS you'd write (pseudocode):
// ```ts
// const STATUS_BAR_DP = 26f;
// ```
private const val STATUS_BAR_DP: Float = 26f

// What:     `private const val DOUBLE_TEXT_SCALE` is the 200 percent system text scale.
// Why:      The titles must stand whole and level with Settings at doubled text too.
//
// In TS you'd write (pseudocode):
// ```ts
// const DOUBLE_TEXT_SCALE = 2f;
// ```
private const val DOUBLE_TEXT_SCALE: Float = 2f

// What:     `private const val EDGE_SLACK_DP` allows for an edge rounded to a whole pixel.
// Why:      Layout rounds each edge to a pixel, and the comparisons are of positions, not sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// const EDGE_SLACK_DP = 1f;
// ```
private const val EDGE_SLACK_DP: Float = 1f

// What:     `private const val SETTINGS_TITLE` is the word drawn in the Settings list's header.
// Why:      Every open page's title must stand on that word's line.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_TITLE = "Settings";
// ```
private const val SETTINGS_TITLE: String = "Settings"

// What:     `private const val FIXTURE_NOTICE` is the invented notice text the gated Licenses read returns.
// Why:      The page has a notice to list once the loading cover leaves.
//
// In TS you'd write (pseudocode):
// ```ts
// const FIXTURE_NOTICE = "Fixture notice for the title case.\n";
// ```
private const val FIXTURE_NOTICE: String = "Fixture notice for the title case.\n"

// What:     `private const val LOADING_WAIT_MS` bounds how long the case waits for the notice read to finish.
// Why:      The test gate completes on the test thread, and a lost wakeup must fail rather than hang.
//
// In TS you'd write (pseudocode):
// ```ts
// const LOADING_WAIT_MS = 5000;
// ```
private const val LOADING_WAIT_MS: Long = 5_000L

// What:     `private const val PAGE_TITLES` names the six pages a wide Settings window opens, in the order the cases
//           press their rows.
// Why:      Each page's title is checked beside the word Settings.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAGE_TITLES = ["Track rows", "Playing track", "Licenses", "Memory for track levels", "Text size", "Permissions"];
// ```
private val PAGE_TITLES: List<String> = listOf(
    "Track rows",
    "Playing track",
    "Licenses",
    "Memory for track levels",
    "Text size",
    "Permissions",
)

// What:     `class WideSettingsPageTitlesWiringTest` holds the cases of the wide Settings page titles.
// Why:      It renders the real host at the review's tablet size and reads the drawn place of every page title.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("wide Settings page titles", () => { /* cases rendered with a test renderer and read back as bounds */ });
// ```
/** Renders the generated whole window on the review's tablet and checks each open page title's drawn place. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = TABLET_QUALIFIER)
class WideSettingsPageTitlesWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a reporting engine, so no audio device is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** View of the composition that receives the dispatched window insets. */
    private lateinit var view: View

    /** Gate the Licenses notice read waits on, so the loading cover stays drawn while the test looks. */
    private val noticesGate: CompletableDeferred<String> = CompletableDeferred()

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

    /** Shows the real player host with the system text scale [fontScale] and waits for its first frames. */
    private fun showWindow(fontScale: Float = 1f) {
        composeTestRule.setContent {
            view = LocalView.current
            /** Density the qualifier gives, so the tablet's pixels per dp stay two while only the text grows. */
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(density = inherited.density, fontScale = fontScale),
                LocalLayoutDirection provides LayoutDirection.Ltr,
            ) {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        readLicenseNotices = { noticesGate.await() },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Dispatches a status bar of [statusBarDp] dp through the composed view and waits for the window to settle. */
    private fun dispatchStatusBar(statusBarDp: Float) {
        /** Device pixels the status bar takes at this window's density, as Android reports them. */
        val statusBarPx: Int = (statusBarDp * composeTestRule.density.density).toInt()
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, statusBarPx, 0, 0))
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Opens the Settings list by pressing the Settings button of the top bar. */
    private fun openSettings() {
        composeTestRule.onNodeWithContentDescription(SETTINGS_TITLE, useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
    }

    /** Presses the Settings row labelled [label] and waits for the page it opens. */
    private fun pressRow(label: String) {
        /** Matcher for the clickable row of [label]; a template row adds its applied line after a comma. */
        val matcher: SemanticsMatcher = if (label == "Track rows" || label == "Playing track") {
            hasContentDescription(label + ", ", substring = true) and hasClickAction()
        } else {
            hasContentDescription(label) and hasClickAction()
        }
        composeTestRule.onNode(matcher).performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** Returns the one heading node drawing [word], the title of a page or the Settings list. */
    private fun titleNode(word: String): SemanticsNodeInteraction =
        composeTestRule.onNode(
            hasText(word) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
            useUnmergedTree = true,
        )

    /** Reads the clipped bounds in dp of [node] in root pixels. */
    private fun clippedBounds(node: SemanticsNode): DpRect = composeTestRule.boundsInDp(node)

    /** Describes a rectangle in dp for a failure message. */
    private fun describe(name: String, place: DpRect): String =
        "$name left=${place.left} top=${place.top} right=${place.right} bottom=${place.bottom}"

    /** The vertical centre of [place] in dp. */
    private fun centreY(place: DpRect): Float = (place.top.value + place.bottom.value) / 2f

    /** Reads the drawn pixels inside [place] from the window picture, in row order. */
    private fun pixelsOf(place: DpRect): List<Int> {
        /** Picture of the whole window the case draws. */
        val picture = composeTestRule.onRoot().captureToImage().toPixelMap()
        /** Device pixels per logical pixel of this window. */
        val density: Float = composeTestRule.density.density
        /** Left edge of the region in picture pixels. */
        val left: Int = (place.left.value * density).roundToInt().coerceIn(0, picture.width - 1)
        /** Top edge of the region in picture pixels. */
        val top: Int = (place.top.value * density).roundToInt().coerceIn(0, picture.height - 1)
        /** Right edge of the region in picture pixels, at least one column after the left edge. */
        val right: Int = (place.right.value * density).roundToInt().coerceIn(left + 1, picture.width)
        /** Bottom edge of the region in picture pixels, at least one row after the top edge. */
        val bottom: Int = (place.bottom.value * density).roundToInt().coerceIn(top + 1, picture.height)
        /** Every pixel of the region, in row order, as ARGB integers. */
        val pixels: MutableList<Int> = mutableListOf()
        for (y in top until bottom) {
            for (x in left until right) {
                pixels += picture[x, y].toArgb()
            }
        }
        return pixels
    }

    /**
     * Opens every page by its row and records why a page title fails beside Settings: not whole (clipped smaller than
     * unclipped), not on Settings' line, or with a status bar moved by another amount than the bar.
     */
    private fun checkEveryPage(): List<String> {
        /** One reason per failed title, each naming the measured places. */
        val problems: MutableList<String> = mutableListOf()
        /** Title of the Settings list, the line every page title must share. */
        val settings = titleNode(SETTINGS_TITLE)
        /** Unclipped bounds of the Settings title in dp. */
        val settingsWhole: DpRect = settings.getUnclippedBoundsInRoot()
        /** Clipped bounds of the Settings title in dp. */
        val settingsClipped: DpRect = clippedBounds(settings.fetchSemanticsNode())
        /** Vertical centre of the Settings title before clipping, the line every page title must stand on. */
        val settingsLine: Float = centreY(settingsWhole)
        if ((settingsWhole.bottom - settingsWhole.top).value - (settingsClipped.bottom - settingsClipped.top).value > EDGE_SLACK_DP) {
            problems += "Settings title is cut: ${describe("clipped", settingsClipped)}; ${describe("whole", settingsWhole)}"
        }
        for (pageTitle in PAGE_TITLES) {
            pressRow(pageTitle)
            /** The open page's title heading. */
            val title = titleNode(pageTitle)
            /** Unclipped bounds of the page title in dp. */
            val whole: DpRect = title.getUnclippedBoundsInRoot()
            /** Clipped bounds of the page title in dp. */
            val clipped: DpRect = clippedBounds(title.fetchSemanticsNode())
            /** Height of the page title drawn after clipping. */
            val drawnHeight: Float = (clipped.bottom - clipped.top).value
            /** Height the page title would have with nothing cut away. */
            val wholeHeight: Float = (whole.bottom - whole.top).value
            /** Width of the page title drawn after clipping. */
            val drawnWidth: Float = (clipped.right - clipped.left).value
            /** Width the page title would have with nothing cut away. */
            val wholeWidth: Float = (whole.right - whole.left).value
            if (wholeHeight - drawnHeight > EDGE_SLACK_DP || wholeWidth - drawnWidth > EDGE_SLACK_DP || drawnHeight <= 0f) {
                problems += "$pageTitle title is cut by clipping: ${describe("clipped", clipped)}; ${describe("whole", whole)}"
            }
            /** Distance between the page title's line and Settings' line in dp. */
            val offLine: Float = centreY(whole) - settingsLine
            if (offLine > EDGE_SLACK_DP || offLine < -EDGE_SLACK_DP) {
                problems += "$pageTitle title is not on Settings' line: ${describe("title", whole)}; ${describe("Settings", settingsWhole)}; off by $offLine dp"
            }
            if (pageTitle == "Licenses") {
                composeTestRule.waitUntil(timeoutMillis = LOADING_WAIT_MS) {
                    composeTestRule.onAllNodesWithText(LICENSES_LOADING_TEXT).fetchSemanticsNodes().isNotEmpty()
                }
                /** Pixels of the title box while the loading cover still stands over the page. */
                val loadingPixels: List<Int> = pixelsOf(whole)
                noticesGate.complete(FIXTURE_NOTICE)
                composeTestRule.waitUntil(timeoutMillis = LOADING_WAIT_MS) {
                    composeTestRule.onAllNodesWithText(LICENSES_LOADING_TEXT).fetchSemanticsNodes().isEmpty()
                }
                composeTestRule.waitForIdle()
                /** Pixels of the same title box once the loading cover has left. */
                val loadedPixels: List<Int> = pixelsOf(titleNode(pageTitle).getUnclippedBoundsInRoot())
                if (loadingPixels != loadedPixels) {
                    problems += "$pageTitle title is painted over while loading: ${describe("title", whole)} differs from the loaded picture"
                }
            }
            dispatchStatusBar(0f)
            /** The same page title after the status bar is removed. */
            val noInsetTitle = titleNode(pageTitle)
            /** Unclipped bounds of the page title with no status bar, in dp. */
            val noInsetWhole: DpRect = noInsetTitle.getUnclippedBoundsInRoot()
            /** Clipped bounds of the page title with no status bar, in dp. */
            val noInsetClipped: DpRect = clippedBounds(noInsetTitle.fetchSemanticsNode())
            /** The Settings title with no status bar, the line the page title must keep on a desktop. */
            val bareSettings = titleNode(SETTINGS_TITLE)
            /** Unclipped bounds of the Settings title with no status bar, in dp. */
            val bareSettingsWhole: DpRect = bareSettings.getUnclippedBoundsInRoot()
            /** Distance between the page title and Settings when no status bar stands, in dp. */
            val bareOffLine: Float = centreY(noInsetWhole) - centreY(bareSettingsWhole)
            if (bareOffLine > EDGE_SLACK_DP || bareOffLine < -EDGE_SLACK_DP) {
                problems += "$pageTitle title is not on Settings' line without a status bar: ${describe("title", noInsetWhole)}; ${describe("Settings", bareSettingsWhole)}; off by $bareOffLine dp"
            }
            /** Distance the page title moved down when the status bar arrived, in dp. */
            val moved: Float = centreY(whole) - centreY(noInsetWhole)
            if ((moved - STATUS_BAR_DP) > EDGE_SLACK_DP || (moved - STATUS_BAR_DP) < -EDGE_SLACK_DP) {
                problems += "$pageTitle title moved by $moved dp with the ${STATUS_BAR_DP} dp status bar: inset ${describe("with", whole)}; bare ${describe("without", noInsetWhole)}"
            }
            /** Height of the page title with no status bar drawn after clipping. */
            val bareDrawnHeight: Float = (noInsetClipped.bottom - noInsetClipped.top).value
            /** Height the page title with no status bar would have with nothing cut away. */
            val bareWholeHeight: Float = (noInsetWhole.bottom - noInsetWhole.top).value
            if (bareWholeHeight - bareDrawnHeight > EDGE_SLACK_DP) {
                problems += "$pageTitle title is cut without a status bar: ${describe("clipped", noInsetClipped)}; ${describe("whole", noInsetWhole)}"
            }
            dispatchStatusBar(STATUS_BAR_DP)
        }
        return problems
    }

    /** With a 26 dp status bar, every page's title stands whole and on Settings' line at normal text. */
    @Test(timeout = CASE_LIMIT_MS)
    fun everyPageTitleStandsWholeAndLevelWithSettingsBesideTheStatusBar() {
        showWindow()
        dispatchStatusBar(STATUS_BAR_DP)
        openSettings()
        /** Reasons the titles fail beside Settings, one per measured place. */
        val problems: List<String> = checkEveryPage()
        assertTrue(problems.joinToString(separator = "\n"), problems.isEmpty())
    }

    /** The same at 200 percent text: growing lines keep every page title whole and on Settings' line. */
    @Test(timeout = CASE_LIMIT_MS)
    fun everyPageTitleStandsWholeAndLevelWithSettingsAtDoubleText() {
        showWindow(fontScale = DOUBLE_TEXT_SCALE)
        dispatchStatusBar(STATUS_BAR_DP)
        openSettings()
        /** Reasons the titles fail beside Settings, one per measured place. */
        val problems: List<String> = checkEveryPage()
        assertTrue(problems.joinToString(separator = "\n"), problems.isEmpty())
    }
}
