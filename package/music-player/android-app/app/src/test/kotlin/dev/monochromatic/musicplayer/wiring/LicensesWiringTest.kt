// Wiring cases of the Licenses row and page, rendered for real under Robolectric over a controller that drives a fake
// engine: the About group at the end of Settings, the row as a button, opening and leaving the page by the Back button,
// the system Back and Escape, the notice text in the lazy list, the loading and failure states, the keyboard scroll,
// the shared page's heading and absent Slint mark, the fold clearance, right to left, reduced motion, 200 percent text
// and the packed asset. The notices are an invented fixture in the format of the real file.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Rect as AndroidRect
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.LICENSES_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.LICENSES_FAILED_TEXT
import dev.monochromatic.musicplayer.core.LICENSES_LOADING_TEXT
import dev.monochromatic.musicplayer.core.LICENSES_ROW_SUPPORTING_TEXT
import dev.monochromatic.musicplayer.core.LICENSES_TITLE
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.generated.Focus
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.readLicenseNoticesAsset
import java.io.IOException
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.runBlocking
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

/** Bound on the Tab walk from the Appearance switch to the Licenses row. */
private const val MAX_TABS_TO_LICENSES: Int = 8

/** A library coordinate that the real notice file lists, so the page is checked against a name a user can look for. */
private const val KNOWN_LIBRARY = "androidx.media3:media3-session:1.11.1"

/** A library that exists nowhere, the only other entry of the fixture. */
private const val INVENTED_LIBRARY = "invented.example:inventedlib:1.0.0"

/** Text of the last block of the fixture, far below the first screen. */
private const val LAST_ENTRY = "Final invented entry"

/** Rule of equal signs, as wide as the real file draws it. */
private val EQUALS_RULE: String = "=".repeat(40)

/** Rule of hyphens, as wide as the real file draws it. */
private val HYPHEN_RULE: String = "-".repeat(40)

/** Test tag of the generated FocusStop that holds the notices and takes the keyboard when the page opens. */
private const val TEXT_FOCUS_TAG: String = "text-focus"

/** Test tag of the generated "Notices" heading text. */
private const val HEADING_TAG: String = "heading-text"

/** Test tag of the generated page header. */
private const val HEADER_TAG: String = "header"

/** Test tag of the generated attribution band that Android leaves out. */
private const val FOLD_ABOUT_TAG: String = "fold-about"

/** Height of the heading line at 100 percent as label-large writes it, in dp. */
private const val HEADING_LABEL_LARGE_DP: Float = 20f

/**
 * Notice text in the format of the real file: a title section, an Android libraries section with the two entries, and
 * 400 invented paragraphs that push [LAST_ENTRY] far off screen.
 */
private val FIXTURE_NOTICES: String = buildString {
    appendLine(EQUALS_RULE)
    appendLine("Invented Player 0.0.0 for Android: license notices")
    appendLine(EQUALS_RULE)
    appendLine()
    appendLine("This invented file lists the licenses of an invented player and of nothing else that anyone has made.")
    appendLine("Its lines are wrapped the way the real file wraps prose, so the page joins them into one paragraph.")
    appendLine()
    appendLine(EQUALS_RULE)
    appendLine("Android libraries (2 artifacts)")
    appendLine(EQUALS_RULE)
    appendLine()
    appendLine("Under Apache-2.0: 2 artifacts")
    appendLine(HYPHEN_RULE)
    appendLine()
    appendLine(KNOWN_LIBRARY)
    appendLine(INVENTED_LIBRARY)
    appendLine()
    (1..400).forEach { number ->
        appendLine("Invented paragraph $number says nothing true about any license, and it is long enough to wrap.")
        appendLine("Its second line is also long enough to count as a wrapped line of prose in the page's reader.")
        appendLine("end of paragraph $number")
        appendLine()
    }
    appendLine(LAST_ENTRY)
}

/** Renders the real host and the Licenses row and page, and checks them through what the screen shows. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class LicensesWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity and exposes it for system Back. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Engine that reports playing changes the way the real one does. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], so no native library or audio device is involved. */
    private val controller = PlayerController(engine)

    /** Input mode switch of the composition, to move from touch to keyboard input. */
    private lateinit var inputModes: InputModeManager

    /** Application context whose preference file holds the settings. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Restores the animator scale and the platform fold tracker after each case. */
    @After
    fun restorePlatformState() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        WindowInfoTracker.reset()
    }

    /** Starts every case with a fresh install's settings and an idle sweep. */
    @Before
    fun resetProcessState() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SweepProgress.reset()
    }

    /** Shows the real host, whose Licenses page reads its text with [notices], and waits for its first frames. */
    private fun showHost(
        notices: suspend () -> String = { FIXTURE_NOTICES },
        direction: LayoutDirection = LayoutDirection.Ltr,
        directionState: State<LayoutDirection> = mutableStateOf(direction),
        fontScale: State<Float> = mutableStateOf(1f),
    ) {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale.value),
                LocalLayoutDirection provides directionState.value,
            ) {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        readLicenseNotices = { _ -> notices() },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The Licenses row of Settings: the clickable node that carries the title and the supporting line. */
    private fun licensesRow(): SemanticsNodeInteraction =
        composeTestRule.onNode(hasContentDescription(LICENSES_TITLE) and hasClickAction())

    /** Scrolls the Settings list to the Licenses row, taps it and waits for the frames the tap causes. */
    private fun openLicenses() {
        licensesRow().performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** Waits until the list shows the fixture's known library, which the page reads off the main thread. */
    private fun waitForNotices() {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithText(KNOWN_LIBRARY, substring = true).fetchSemanticsNodes().isNotEmpty()
        }
    }

    /** True when a node with exactly [text] is on screen. */
    private fun hasNodeWithText(text: String): Boolean =
        composeTestRule.onAllNodesWithText(text).fetchSemanticsNodes().isNotEmpty()

    /** Bounds in root pixels of every drawn node carrying [tag] in the unmerged tree. */
    private fun taggedBounds(tag: String): List<androidx.compose.ui.geometry.Rect> =
        composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)
            .fetchSemanticsNodes()
            .map { node -> node.boundsInRoot }
            .filter { rect -> rect.width > 0f && rect.height > 0f }

    /** Bounds in root pixels of every drawn notice block text inside the notice list's viewport. */
    private fun noticeTextBounds(): List<androidx.compose.ui.geometry.Rect> {
        /** Bounds of the notice list's focus region, which holds only the notice block texts. */
        val list: androidx.compose.ui.geometry.Rect = composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG, useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        return composeTestRule.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Text), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .filter { node ->
                val hasText = node.config.contains(SemanticsProperties.Text)
                val bounds = node.boundsInRoot
                hasText && bounds.width > 0f && bounds.height > 0f &&
                    bounds.right > list.left + 1f && bounds.left < list.right - 1f &&
                    bounds.bottom > list.top + 1f && bounds.top < list.bottom - 1f
            }
            .map { node -> node.boundsInRoot }
    }

    /** Back from the page on a narrow window gives the keyboard to the row that opened it, not to the first row. */
    @Test
    fun backFromTheNarrowPageReturnsTheKeyboardToItsRow() {
        showHost()
        composeTestRule.onNodeWithContentDescription("Settings").performClick()
        composeTestRule.waitForIdle()
        assertEquals("Settings opens on its first row", "template-0", Focus.settingsRow.value)
        openLicenses()
        waitForNotices()
        composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION).performClick()
        composeTestRule.waitForIdle()
        assertEquals("the keyboard is on the row that opened the page", "licenses", Focus.settingsRow.value)
    }

    /** Number of composed notice block texts in the list. */
    private fun noticeTextCount(): Int = noticeTextBounds().size

    /** Makes the window report [reports] from the platform layout tracker. */
    private fun reportFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
    }

    //region The row

    /** The About group comes after the Playback group, and its row is a button labelled by its title. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theRowSitsInAnAboutGroupAfterAppearance() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNodeWithText("About").assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        licensesRow().assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        val aboutTop = composeTestRule.onNodeWithText("About").getUnclippedBoundsInRoot().top
        val switchBottom = composeTestRule.onNode(isToggleable() and hasContentDescription("Invert theme")).getUnclippedBoundsInRoot().bottom
        assertTrue("About starts below the Appearance row: $aboutTop and $switchBottom", aboutTop >= switchBottom)
        val rowTop = licensesRow().getUnclippedBoundsInRoot().top
        assertTrue("the row sits under its heading: $rowTop and $aboutTop", rowTop >= aboutTop)
    }

    /** The row is 72 dp tall, like the rows above it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theRowIsAsTallAsTheOtherRows() {
        showHost()
        composeTestRule.openSettings()
        val bounds = licensesRow().getUnclippedBoundsInRoot()
        assertOneLineRowHeight(bounds.bottom.value - bounds.top.value)
    }

    /** Tab walks through the Settings rows to Licenses, and Enter opens the page. */
    @Test(timeout = CASE_LIMIT_MS)
    fun tabReachesTheRowAfterTheSwitchAndEnterOpensThePage() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.useKeyboard(inputModes)
        val list = composeTestRule.onNode(hasContentDescription("Settings"))
        list.requestFocus()
        composeTestRule.waitForIdle()
        list.performKeyInput { pressKey(Key.MoveHome) }
        composeTestRule.waitForIdle()
        repeat(MAX_TABS_TO_LICENSES) {
            list.performKeyInput { pressKey(Key.Tab) }
            composeTestRule.waitForIdle()
        }
        list.performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION).assertExists()
    }

    //endregion

    //region The page

    /** A tap opens the page: its header, its Back label, the shared Notices heading and a known library are there. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapOpensThePageWithTheNotices() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION).assertExists()
        composeTestRule.onNodeWithText(LICENSES_TITLE).assertExists()
        composeTestRule.onNodeWithText("Notices").assertExists()
        composeTestRule.onNodeWithText("Invented Player 0.0.0 for Android: license notices")
            .assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        composeTestRule.onNodeWithText("Android libraries (2 artifacts)")
            .assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        composeTestRule.onNodeWithText("Under Apache-2.0: 2 artifacts")
            .assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        composeTestRule.onNodeWithText(
            "This invented file lists the licenses of an invented player and of nothing else that anyone has made. " +
                "Its lines are wrapped the way the real file wraps prose, so the page joins them into one paragraph.",
        ).assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.Heading))
        composeTestRule.onNodeWithText(KNOWN_LIBRARY, substring = true).assertExists()
        composeTestRule.onNodeWithText(INVENTED_LIBRARY, substring = true).assertExists()
        assertTrue("the Settings groups are gone", !hasNodeWithText("Templates"))
    }

    /** The generated page is not built while Settings stands, and is there once its row is pressed. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSharedPageIsBuiltOnlyWhenOpened() {
        showHost()
        composeTestRule.openSettings()
        assertTrue(
            "the generated notices stop is absent before opening",
            composeTestRule.onAllNodesWithTag(TEXT_FOCUS_TAG, useUnmergedTree = true)
                .fetchSemanticsNodes().isEmpty(),
        )
        openLicenses()
        waitForNotices()
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG, useUnmergedTree = true).assertExists()
        assertTrue(
            "the notice blocks are drawn",
            noticeTextCount() > 0,
        )
    }

    /** The Notices heading sits one heading padding below the header because Android shows no Slint mark band. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNoticesHeadingSitsDirectlyBelowTheHeaderWithoutTheSlintMark() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.onNodeWithText("Notices").assertExists()
        val header = composeTestRule.onNodeWithTag(HEADER_TAG, useUnmergedTree = true).getUnclippedBoundsInRoot()
        val heading = composeTestRule.onNodeWithTag(HEADING_TAG, useUnmergedTree = true).getUnclippedBoundsInRoot()
        val gap = heading.top.value - header.bottom.value
        assertTrue("the heading starts $gap dp below the header, not past a 112 dp band", gap in 8f..24f)
        assertTrue(
            "the Slint attribution band is absent on Android",
            composeTestRule.onAllNodesWithTag(FOLD_ABOUT_TAG, useUnmergedTree = true).fetchSemanticsNodes().isEmpty(),
        )
    }

    /** The Back button returns to Settings, whose groups show again. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theBackButtonReturnsToSettings() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertExists()
        licensesRow().assertExists()
        composeTestRule.onNodeWithContentDescription("Back to player").assertExists()
    }

    /** The system Back returns to Settings, and a second system Back returns to the player. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSystemBackReturnsToSettingsThenToThePlayer() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertExists()
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SETTINGS_BUTTON_LABEL).assertExists()
        assertTrue("Settings is gone", !hasNodeWithText("Templates"))
    }

    /** The page shows its loading words while it loads, then the lazy list of notice lines. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLoadingStateShowsWordsUntilTheTextArrives() {
        /** Text that arrives when the test releases it. */
        val gate = CompletableDeferred<String>()
        showHost(notices = { gate.await() })
        composeTestRule.openSettings()
        openLicenses()
        composeTestRule.onNodeWithText(LICENSES_LOADING_TEXT).assertExists()
        gate.complete(FIXTURE_NOTICES)
        waitForNotices()
        assertTrue("the loading words are gone", !hasNodeWithText(LICENSES_LOADING_TEXT))
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG, useUnmergedTree = true).assertExists()
    }

    /** A notice file that cannot be read shows the failure message and keeps Back working. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anUnreadableFileShowsTheFailureMessage() {
        showHost(notices = { throw IOException("invented failure") })
        composeTestRule.openSettings()
        openLicenses()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { hasNodeWithText(LICENSES_FAILED_TEXT) }
        composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertExists()
    }

    /** The list draws only the lines near the top: far fewer than the fixture's lines are composed. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theListIsLazy() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        val built = noticeTextCount()
        assertTrue("a few notice blocks are drawn: $built", built in 1 until 150)
        assertTrue("the last entry is not composed", !hasNodeWithText(LAST_ENTRY))
    }

    /** The notices take the keyboard when the page opens: End scrolls to the last entry and Home returns to the first. */
    @Test(timeout = CASE_LIMIT_MS)
    fun endAndHomeScrollTheFocusedList() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).assertIsFocused()
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).performKeyInput { pressKey(Key.MoveEnd) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText(LAST_ENTRY, substring = true).assertExists()
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).performKeyInput { pressKey(Key.MoveHome) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText(KNOWN_LIBRARY, substring = true).assertExists()
    }

    /** Page Down moves the list by most of a screen, so the first entry leaves the screen. */
    @Test(timeout = CASE_LIMIT_MS)
    fun pageDownMovesTheListByAScreen() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).requestFocus()
        repeat(times = 3) {
            composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).performKeyInput { pressKey(Key.PageDown) }
            composeTestRule.waitForIdle()
        }
        assertTrue("the first entries scrolled away", !hasNodeWithText("Android libraries (2 artifacts)"))
    }

    /** In dark the page is pure black, like the Settings page it opens from. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun theDarkPageIsTrueBlack() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        val image = composeTestRule.onRoot().captureToImage().toPixelMap()
        assertEquals("the page is pure black", 0xFF000000.toInt(), image[4, (40 * PIXELS_PER_DP).toInt()].toArgb())
    }

    /** A lying fold moves every notice line's words off its band while the page stays open. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLyingFoldMovesTheNoticeLinesOffItsBand() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        /** Bounds of the visible notice blocks before any fold. */
        val placed = noticeTextBounds().sortedBy { rect -> rect.top }
        assertTrue("some notice blocks are drawn", placed.isNotEmpty())
        /** Bottom edge in root pixels of the page header. */
        val headerBottom = composeTestRule.onNodeWithTag(HEADER_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot().bottom.value
        /** A notice line below the header, where the reported fold crosses it. */
        val target = placed.first { rect -> rect.top > headerBottom }
        /** Middle of that line in root pixels, where the reported fold crosses it. */
        val middlePx = (target.top + target.bottom) / 2f
        /** Top edge in root pixels of the horizontal fold across the middle of the notice line. */
        val foldTopPx = (middlePx - 12f).toInt()
        /** Bottom edge in root pixels of that fold. */
        val foldBottomPx = (middlePx + 12f).toInt()
        /** The horizontal fold the platform reports across the notice line. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, foldTopPx, 2000, foldBottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        /** Middle of the reported fold in logical pixels. */
        val centreDp = (foldTopPx + foldBottomPx) / 2f / PIXELS_PER_DP
        /** The physical crease floor in logical pixels. */
        val floorDp = CREASE_FLOOR_WIDTH_PX / PIXELS_PER_DP
        /** Half of the taller of the physical floor and the reported fold band in logical pixels. */
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / PIXELS_PER_DP) / 2f
        /** Top of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val topDp = floor(centreDp - halfDp)
        /** Bottom of the widened band in logical pixels. */
        val bottomDp = ceil(centreDp + halfDp)
        for (bounds in noticeTextBounds() + taggedBounds(HEADING_TAG)) {
            val top = bounds.top / PIXELS_PER_DP
            val bottom = bounds.bottom / PIXELS_PER_DP
            assertTrue(
                "a notice text at $top..$bottom dp lies on the fold band $topDp..$bottomDp",
                bottom <= topDp + 0.5f || top >= bottomDp - 0.5f,
            )
        }
    }

    /** An upright fold keeps the embedded page's words clear of the crease on both sides. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun anUprightFoldKeepsThePageTextClearOfTheCrease() {
        /** Width of the unfolded inner display in pixels. */
        val widthPx = (851 * PIXELS_PER_DP).toInt()
        /** Middle of the unfolded inner display in pixels. */
        val centrePx = widthPx / 2
        /** Width of one reported vertical crease in pixels. */
        val creasePx = 12
        /** The vertical fold the platform reports at the middle of the window. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect =
                AndroidRect(centrePx - creasePx / 2, 0, centrePx + creasePx / 2, 2100)
            override val isSeparating: Boolean = false
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(listOf(fold)))
        reportFolds(reports)
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        /** Half the total clearance the crease keeps between the panes' text, in pixels. */
        val clearancePx = maxOf(CREASE_FLOOR_WIDTH_PX, creasePx.toFloat()) / 2f
        val blocks = noticeTextBounds()
        assertTrue("the embedded page draws notice blocks", blocks.isNotEmpty())
        /** The page's place and the text's place in it are each rounded to a whole pixel, so each can miss by one. */
        val roundingPx = 2f
        for (lineBounds in blocks) {
            assertTrue(
                "a notice block starts at ${lineBounds.left}, inside the crease clearance ${centrePx + clearancePx}",
                lineBounds.left >= centrePx + clearancePx - roundingPx,
            )
        }
    }

    /** In the wide layout the page title, the Notices heading and the first notice text start at one edge. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theWidePageTextStartsAtItsHeadingEdgeAtBothTextSizesAndDirections() {
        /** Reading direction of the host, changed by each corner of the matrix. */
        val direction = mutableStateOf(LayoutDirection.Ltr)
        /** System text scale of the host, changed by each corner of the matrix. */
        val scale = mutableStateOf(1f)
        showHost(directionState = direction, fontScale = scale)
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        for (nextDirection in listOf(LayoutDirection.Ltr, LayoutDirection.Rtl)) {
            for (nextScale in listOf(1f, 2f)) {
                direction.value = nextDirection
                scale.value = nextScale
                composeTestRule.waitForIdle()
                /** Bounds in dp of the page title. */
                val heading = composeTestRule.onAllNodes(
                    hasText(LICENSES_TITLE) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
                    useUnmergedTree = true,
                )[0].getUnclippedBoundsInRoot()
                /** Start edge in dp of the page title. */
                val headingStart = startEdge(heading, nextDirection)
                /** Bounds in dp of the Notices heading. */
                val notices = composeTestRule.onNodeWithTag(HEADING_TAG, useUnmergedTree = true)
                    .getUnclippedBoundsInRoot()
                /** Bounds in dp of the first notice block's text. */
                val noticeText = composeTestRule
                    .onNodeWithText(KNOWN_LIBRARY, substring = true, useUnmergedTree = true)
                    .getUnclippedBoundsInRoot()
                for ((name, bounds) in listOf("Notices heading" to notices, "notice text" to noticeText)) {
                    assertEquals(
                        "$name at $nextDirection and $nextScale scale",
                        headingStart,
                        startEdge(bounds, nextDirection),
                        PAGE_EDGE_SLACK_DP,
                    )
                }
            }
        }
    }

    /** In right-to-left reading the header mirrors and Back still returns to Settings. */
    @Test(timeout = CASE_LIMIT_MS)
    fun rightToLeftMirrorsTheHeaderAndPresses() {
        showHost(direction = LayoutDirection.Rtl)
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        /** Full width of the window in root pixels. */
        val width = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot.width
        /** The Back target, which sits at the start edge, on the right in right-to-left reading. */
        val back = composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION)
            .fetchSemanticsNode().boundsInRoot
        /** The page title, which stands left of the Back target in right-to-left reading. */
        val title = composeTestRule.onNodeWithText(LICENSES_TITLE)
            .fetchSemanticsNode().boundsInRoot
        assertTrue("the Back target mirrors to the end side: ${back.left} of $width", back.left > width / 2f)
        assertTrue("the title stands left of the Back target: $title and $back", title.left < back.left)
        assertTrue("notice blocks are drawn", noticeTextBounds().isNotEmpty())
        composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertExists()
    }

    /** With animator animations switched off the page still opens, scrolls and returns. */
    @Test(timeout = CASE_LIMIT_MS)
    fun reducedMotionKeepsThePageScrollable() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).requestFocus()
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).performKeyInput { pressKey(Key.MoveEnd) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText(LAST_ENTRY, substring = true).assertExists()
        composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertExists()
    }

    /** At 200 percent text the heading and the notice lines grow, and the list still scrolls. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePageGrowsAndScrollsAtTwoHundredPercentText() {
        /** System text scale the case doubles while the page stands. */
        val scale: MutableState<Float> = mutableStateOf(1f)
        showHost(fontScale = scale)
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        /** Heading bounds in dp at 100 percent text. */
        val headingBoundsAt100 = composeTestRule.onNodeWithTag(HEADING_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Heading height in dp at 100 percent text. */
        val headingAt100 = (headingBoundsAt100.bottom - headingBoundsAt100.top).value
        /** Bounds in dp of a known notice line at 100 percent text. */
        val lineBoundsAt100 = composeTestRule.onNodeWithText(KNOWN_LIBRARY, substring = true, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Height in dp of a known notice line at 100 percent text. */
        val lineAt100 = (lineBoundsAt100.bottom - lineBoundsAt100.top).value
        assertTrue("the heading is at least its label-large line: $headingAt100", headingAt100 >= HEADING_LABEL_LARGE_DP - 1f)
        composeTestRule.runOnIdle { scale.value = 2f }
        composeTestRule.waitForIdle()
        /** Heading bounds in dp at 200 percent text. */
        val headingBoundsAt200 = composeTestRule.onNodeWithTag(HEADING_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Heading height in dp at 200 percent text. */
        val headingAt200 = (headingBoundsAt200.bottom - headingBoundsAt200.top).value
        /** Bounds in dp of a known notice line at 200 percent text. */
        val lineBoundsAt200 = composeTestRule.onNodeWithText(KNOWN_LIBRARY, substring = true, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Height in dp of a known notice line at 200 percent text. */
        val lineAt200 = (lineBoundsAt200.bottom - lineBoundsAt200.top).value
        assertTrue("the heading grows at 200 percent: $headingAt100 to $headingAt200", headingAt200 > headingAt100 * 1.5f)
        assertTrue("a notice line grows at 200 percent: $lineAt100 to $lineAt200", lineAt200 > lineAt100 * 1.5f)
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).requestFocus()
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).performKeyInput { pressKey(Key.MoveEnd) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText(LAST_ENTRY, substring = true).assertExists()
    }

    /** Licenses replaces the detail only. Both the list and the selected row remain available. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun unfoldedLicensesSharesTheWindowWithTheSettingsList() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        licensesRow().assert(SemanticsMatcher.expectValue(SemanticsProperties.Selected, true))
        val row = licensesRow().getUnclippedBoundsInRoot()
        val notices = composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG, useUnmergedTree = true)
        assertTrue(notices.getUnclippedBoundsInRoot().left >= row.right)
        composeTestRule.onNodeWithContentDescription(LICENSES_BACK_DESCRIPTION).assertDoesNotExist()
        composeTestRule.onNode(hasContentDescription("Track rows", substring = true) and hasClickAction()).performScrollTo().performClick()
        composeTestRule.waitForIdle()
        notices.assertDoesNotExist()
        licensesRow().assert(SemanticsMatcher.expectValue(SemanticsProperties.Selected, false))
    }

    /** Back closes the wide Settings view from either detail. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun systemBackClosesWideSettingsWithLicensesSelected() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertDoesNotExist()
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG, useUnmergedTree = true).assertDoesNotExist()
    }

    /** The same rule applies when Escape comes from the focused notices list. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun escapeClosesWideSettingsWithLicensesSelected() {
        showHost()
        composeTestRule.openSettings()
        openLicenses()
        waitForNotices()
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).requestFocus()
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG).performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertDoesNotExist()
        composeTestRule.onNodeWithTag(TEXT_FOCUS_TAG, useUnmergedTree = true).assertDoesNotExist()
    }

    //endregion

    //region The packed asset

    /** The asset the build packs into every variant opens, and holds the notices or the development note. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePackedAssetIsReadable() {
        val text: String = runBlocking {
            readLicenseNoticesAsset(ApplicationProvider.getApplicationContext())
        }
        assertTrue(
            "the asset holds the notices or the note of a development build, but starts: ${text.take(80)}",
            text.contains("Android libraries (") || text.contains("carries no third-party license notices"),
        )
    }

    //endregion
}
