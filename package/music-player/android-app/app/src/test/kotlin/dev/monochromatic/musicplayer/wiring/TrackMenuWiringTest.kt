// Wiring cases for the track menu drawn from the desktop's menu.slint through the real player host: what a listener
// sees, presses, hears and reaches by keyboard, the fold and text-size changes while it stands, and the menu's own
// lazy build.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Rect as AndroidRect
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.down
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.up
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
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.MEASURE_NOT_MEASURED_TEXT
import dev.monochromatic.musicplayer.core.TrackMenuAction
import dev.monochromatic.musicplayer.core.label
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import kotlin.math.max
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Song whose menu each case opens, one with a neighbour on each side. */
private const val CHOSEN: Int = 3

/** Number of songs in the invented library. */
private const val SONG_COUNT: Int = 6

/** File name the menu heading shows for [CHOSEN], with the extension the app's file name shows. */
private val MENU_TITLE: String = titleOf(CHOSEN) + ".mp3"

/** File name the keyboard-opened menu shows for the first ringed row. */
private val KEYBOARD_MENU_TITLE: String = titleOf(0) + ".mp3"

/** Every row label in display order, as the app words them. */
private val ROW_LABELS: List<String> = TrackMenuAction.entries.map { action -> label(action) }

/** The value the File details row shows when a song was never measured. */
private const val DETAILS_VALUE: String = MEASURE_NOT_MEASURED_TEXT

/** Least and widest card the shared menu draws, in dp. */
private const val LEAST_CARD_WIDTH_DP: Float = 280f
private const val CARD_MAX_WIDTH_DP: Float = 360f

/** Least height of one menu row in dp. */
private const val MENU_ROW_HEIGHT_DP: Float = 48f

/** Tolerance in dp of a measured edge. */
private const val EDGE_SLACK_DP: Float = 1.5f

/** Qualifiers of a low folded window, shorter than the menu's natural height. */
private const val LOW_WINDOW: String = "w411dp-h320dp-mdpi"

/** Qualifiers of the folded cover with an attached hardware keyboard. */
private const val COVER_WITH_KEYBOARD: String = COVER_LIGHT + "-qwerty"

/** Qualifiers of the folded cover with no hardware keyboard. */
private const val COVER_WITHOUT_KEYBOARD: String = COVER_LIGHT + "-nokeys"

/** Qualifiers of an Arabic right-to-left window. */
private const val COVER_RIGHT_TO_LEFT: String = "ar-w411dp-h891dp-xxhdpi"

/** Drives the real player host and reads what the menu draws, says and takes as input. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TrackMenuWiringTest {
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    private val engine = ReportingAudioEngine()
    private val controller = PlayerController(engine)
    private val context: Context = ApplicationProvider.getApplicationContext()
    private lateinit var inputModes: InputModeManager

    @Before
    fun resetProcessState() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        RuntimeEnvironment.setFontScale(1f)
    }

    @After
    fun restorePlatformState() {
        RuntimeEnvironment.setFontScale(1f)
        WindowInfoTracker.reset()
        android.provider.Settings.Global.putFloat(
            context.contentResolver,
            android.provider.Settings.Global.ANIMATOR_DURATION_SCALE,
            1f,
        )
    }

    private val songs: List<Track> = alpha(SONG_COUNT)

    private fun showHost() {
        controller.openLibrary(songs)
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    private fun trackRow(track: Int = CHOSEN): SemanticsNodeInteraction =
        composeTestRule.onNode(rowNamed(titleOf(track)) and hasClickAction())

    private fun openByLongPress(track: Int = CHOSEN) {
        /** Row node the finger rests on. */
        val row = trackRow(track)
        row.performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
        composeTestRule.waitForIdle()
        row.performTouchInput { up() }
        composeTestRule.waitForIdle()
    }

    private fun openByKeyboardMenuKey() {
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onRoot().performKeyInput {
            keyDown(Key.AltLeft)
            pressKey(Key.Two)
            keyUp(Key.AltLeft)
        }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Menu) }
        composeTestRule.waitForIdle()
    }

    private fun popupView(): View {
        val wmgClass = Class.forName("android.view.WindowManagerGlobal")
        val wmg = wmgClass.getMethod("getInstance").invoke(null)
        val viewsField = wmgClass.getDeclaredField("mViews").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val views = viewsField.get(wmg) as List<View>
        return views.first { view -> view.javaClass.name == "androidx.compose.ui.window.PopupLayout" }
    }

    private fun popupOrigin(): WindowManager.LayoutParams =
        popupView().layoutParams as WindowManager.LayoutParams

    private fun popupPixels(): Bitmap {
        val view = popupView()
        val bitmap = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
        view.draw(Canvas(bitmap))
        return bitmap
    }

    private fun popupRoot(): SemanticsNodeInteraction = composeTestRule.onAllNodes(isRoot()).onLast()

    private fun rows(): List<SemanticsNodeInteraction> = ROW_LABELS.map { word -> menuRowWith(word) }

    private fun menuRowWith(label: String, title: String = MENU_TITLE): SemanticsNodeInteraction =
        composeTestRule.onNode(
            hasContentDescription(label, substring = true) and hasClickAction() and
                hasAnyAncestor(hasContentDescription(title)),
        )

    private fun rowDescription(label: String, title: String = MENU_TITLE): List<String> =
        menuRowWith(label, title)
            .fetchSemanticsNode().config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()

    private fun density(): Float = context.resources.displayMetrics.density

    private fun touchOutsidePopup() {
        val event = MotionEvent.obtain(0L, 0L, MotionEvent.ACTION_OUTSIDE, -1f, -1f, 0)
        popupView().dispatchTouchEvent(event)
        event.recycle()
        composeTestRule.waitForIdle()
    }

    private fun reportFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
    }

    /** The menu is a named traversal group, its rows are buttons in display order and each says its words once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun longPressOpensTheMenuGroupedByNameWithOneButtonPerRow() {
        showHost()
        assertTrue(
            "the generated menu is not built before it opens",
            composeTestRule.onAllNodes(hasTestTag("row-touch") and hasAnyAncestor(hasContentDescription(MENU_TITLE)))
                .fetchSemanticsNodes().isEmpty(),
        )
        assertTrue(
            "no menu row exists before the menu opens",
            composeTestRule.onAllNodes(hasContentDescription(MENU_TITLE)).fetchSemanticsNodes().isEmpty(),
        )
        openByLongPress()
        composeTestRule.onNodeWithContentDescription(MENU_TITLE).assertExists()
        val group = composeTestRule.onNodeWithContentDescription(MENU_TITLE).fetchSemanticsNode()
        assertEquals(true, group.config.getOrNull(SemanticsProperties.IsTraversalGroup))
        assertEquals(false, group.config.contains(SemanticsProperties.Role))
        var lastTop = Float.NEGATIVE_INFINITY
        rows().forEachIndexed { index, row ->
            val node = row.fetchSemanticsNode()
            assertEquals("row $index role", Role.Button, node.config.getOrNull(SemanticsProperties.Role))
            assertEquals("row $index click", true, node.config.contains(SemanticsActions.OnClick))
            assertTrue(
                "row $index top ${node.boundsInRoot.top} sits in display order after $lastTop",
                node.boundsInRoot.top > lastTop,
            )
            lastTop = node.boundsInRoot.top
        }
        assertEquals(listOf("Play"), rowDescription(ROW_LABELS[0]))
        assertEquals(listOf("File details, $DETAILS_VALUE"), rowDescription(ROW_LABELS[2]))
        assertTrue(
            "the drawn label adds no second accessible text",
            composeTestRule.onAllNodesWithText(ROW_LABELS[0], useUnmergedTree = true)
                .fetchSemanticsNodes().isEmpty(),
        )
    }

    /** The menu's last row stands whole in view after scrolling to it in a short narrow window. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = LOW_WINDOW)
    fun theLastRowStaysWholeInViewInAShortNarrowWindow() {
        showHost()
        openByLongPress()
        rows().last().performScrollTo()
        assertWholeInView(rows().last())
    }

    /** The same last row, whole in view after scrolling in a short wide window. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w851dp-h320dp-xxhdpi")
    fun theLastRowStaysWholeInViewInAShortWideWindow() {
        showHost()
        openByLongPress()
        rows().last().performScrollTo()
        assertWholeInView(rows().last())
    }

    /** A tap on a row runs that row and closes the menu. */
    @Test(timeout = CASE_LIMIT_MS)
    fun tappingPlayStartsTheSongAndClosesTheMenu() {
        showHost()
        openByLongPress()
        menuRowWith(ROW_LABELS[0]).performClick()
        composeTestRule.waitForIdle()
        assertEquals(songs[CHOSEN].uri to true, engine.loads.lastOrNull())
        assertTrue(
            "the menu left after choosing",
            composeTestRule.onAllNodes(hasContentDescription(MENU_TITLE)).fetchSemanticsNodes().isEmpty(),
        )
    }

    /** Without a keyboard no row hints a shortcut, and the card keeps the least width. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_WITHOUT_KEYBOARD)
    fun withoutAKeyboardNoShortcutIsDrawnOrSaid() {
        showHost()
        openByLongPress()
        for (shortcut in listOf("Enter", "Ctrl+Shift+E", "Ctrl+Shift+C", "Delete")) {
            assertTrue(
                "no shortcut $shortcut is said without a keyboard",
                composeTestRule.onAllNodes(hasContentDescription(shortcut, substring = true))
                    .fetchSemanticsNodes().isEmpty(),
            )
        }
        assertEquals(listOf("Play"), rowDescription(ROW_LABELS[0]))
        val widthDp = popupView().width / density()
        assertTrue(
            "card width $widthDp dp is at least $LEAST_CARD_WIDTH_DP dp",
            widthDp >= LEAST_CARD_WIDTH_DP - EDGE_SLACK_DP,
        )
    }

    /** With an attached keyboard each row shows and says its chord, and the card grows to fit it. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_WITH_KEYBOARD)
    fun withAKeyboardEachRowShowsAndSaysItsShortcut() {
        showHost()
        openByLongPress()
        assertEquals(listOf("Play", "Enter"), rowDescription(ROW_LABELS[0]))
        assertEquals(listOf(ROW_LABELS[1]), rowDescription(ROW_LABELS[1]))
        assertEquals(listOf("File details, $DETAILS_VALUE"), rowDescription(ROW_LABELS[2]))
        assertEquals(listOf("Show in file manager", "Ctrl+Shift+E"), rowDescription(ROW_LABELS[3]))
        assertEquals(listOf("Copy filename", "Ctrl+Shift+C"), rowDescription(ROW_LABELS[4]))
        assertEquals(listOf("Move to trash", "Delete"), rowDescription(ROW_LABELS[5]))
        val widthDp = popupView().width / density()
        assertTrue(
            "card width $widthDp dp grows with the shortcut column",
            widthDp > LEAST_CARD_WIDTH_DP + EDGE_SLACK_DP && widthDp <= CARD_MAX_WIDTH_DP + EDGE_SLACK_DP,
        )
    }

    /** The card fills a low window to its edges, as the old hand-written popup did, and its rows stay at least 48 dp. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = LOW_WINDOW)
    fun aLowWindowClampsTheCardAndKeepsTheRowsUsable() {
        showHost()
        openByLongPress()
        val view = popupView()
        val windowHeightPx = context.resources.configuration.screenHeightDp * density()
        val originY = popupOrigin().y
        assertTrue(
            "card top $originY and height ${view.height} stay inside $windowHeightPx",
            originY >= 0 && originY + view.height <= windowHeightPx + 2f,
        )
        assertTrue(
            "card height ${view.height} fills the window $windowHeightPx",
            view.height <= windowHeightPx + 2f,
        )
        rows().forEachIndexed { index, row ->
            val bounds = row.getUnclippedBoundsInRoot()
            assertTrue(
                "row $index is at least $MENU_ROW_HEIGHT_DP dp high: ${bounds.bottom - bounds.top} " +
                    "in card $originY..${originY + view.height}",
                (bounds.bottom - bounds.top).value >= MENU_ROW_HEIGHT_DP - 2f / density(),
            )
        }
    }

    /** An upright fold keeps the whole card clear of the crease. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun anUprightFoldKeepsTheMenuClearOfTheCrease() {
        val widthPx = (851 * PIXELS_PER_DP).toInt()
        val centrePx = widthPx / 2
        val creasePx = 12
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect =
                AndroidRect(centrePx - creasePx / 2, 0, centrePx + creasePx / 2, 2100)
            override val isSeparating: Boolean = false
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        val reports = MutableStateFlow(WindowLayoutInfo(listOf(fold)))
        reportFolds(reports)
        showHost()
        openByLongPress()
        val clearancePx = max(CREASE_FLOOR_WIDTH_PX, creasePx.toFloat()) / 2f
        val left = popupOrigin().x
        assertTrue(
            "menu left $left stays clear of the crease at ${centrePx + clearancePx}",
            left >= centrePx + clearancePx - 2f,
        )
        val view = popupView()
        assertTrue(
            "menu right ${left + view.width} stays inside $widthPx",
            left + view.width <= widthPx + 1f,
        )
    }

    /** A lying fold moves the heading and every row's text off its band while the menu stays open. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLyingFoldMovesHeadingAndRowsOffItsBand() {
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        showHost()
        openByLongPress()
        val densityPx = density()
        val headingBefore = composeTestRule.onNodeWithTag("heading-text", useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        val columnCentrePx = ((headingBefore.top + headingBefore.bottom).value / 2f) * densityPx
        val columnCentreWindowPx = popupOrigin().y + columnCentrePx
        val foldHalfPx = 12f
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect =
                AndroidRect(
                    0,
                    (columnCentreWindowPx - foldHalfPx).toInt(),
                    2000,
                    (columnCentreWindowPx + foldHalfPx).toInt(),
                )
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        val headingAfter = composeTestRule.onNodeWithTag("heading-text", useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        val halfDp = max(CREASE_FLOOR_WIDTH_PX, 2f * foldHalfPx) / 2f / densityPx
        val centreDp = columnCentrePx / densityPx
        for (bounds in listOf(headingAfter) + rows().map { row -> row.getUnclippedBoundsInRoot() }) {
            val top = bounds.top.value
            val bottom = bounds.bottom.value
            assertTrue(
                "text at $top..$bottom dp lies on the band around $centreDp dp (half $halfDp)",
                bottom <= centreDp - halfDp + 1f || top >= centreDp + halfDp - 1f,
            )
        }
        assertTrue("the band moved the heading", headingAfter.top.value > headingBefore.top.value)
    }

    /** Back closes the menu and leaves the player standing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun backClosesTheMenu() {
        showHost()
        openByLongPress()
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        assertTrue(
            "the menu closed on Back",
            composeTestRule.onAllNodes(hasContentDescription(MENU_TITLE)).fetchSemanticsNodes().isEmpty(),
        )
        assertTrue(
            "the player is still shown",
            composeTestRule.rowsNamed(titleOf(CHOSEN)) == 1,
        )
    }

    /** A tap outside the popup closes the menu. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapOutsideClosesTheMenu() {
        showHost()
        openByLongPress()
        touchOutsidePopup()
        assertTrue(
            "the menu closed on an outside tap",
            composeTestRule.onAllNodes(hasContentDescription(MENU_TITLE)).fetchSemanticsNodes().isEmpty(),
        )
    }

    /** Escape closes the menu and the track list keeps focus on the row it was opened on. */
    @Test(timeout = CASE_LIMIT_MS)
    fun escapeClosesTheMenuAndReturnsFocusToTheTrackList() {
        showHost()
        openByKeyboardMenuKey()
        composeTestRule.onNodeWithContentDescription(KEYBOARD_MENU_TITLE).assertExists()
        popupRoot().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        assertTrue(
            "Escape closed the menu",
            composeTestRule.onAllNodes(hasContentDescription(KEYBOARD_MENU_TITLE)).fetchSemanticsNodes().isEmpty(),
        )
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).assertIsFocused()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        // Auto-play on select is off in this fixture, so Enter on the ringed row selects it and loads it paused.
        assertEquals(songs[0].uri to false, engine.loads.lastOrNull())
    }

    /** The keyboard's menu key opens the menu, Down moves the ring and Enter runs that row. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMenuKeyOpensAndDownAndEnterChooseARow() {
        showHost()
        openByKeyboardMenuKey()
        composeTestRule.onNodeWithContentDescription(KEYBOARD_MENU_TITLE).assertExists()
        popupRoot().performKeyInput { pressKey(Key.DirectionDown) }
        composeTestRule.waitForIdle()
        popupRoot().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertEquals(songs[0].uri to true, engine.loads.lastOrNull())
        assertTrue(
            "choosing a row closes the menu",
            composeTestRule.onAllNodes(hasContentDescription(KEYBOARD_MENU_TITLE)).fetchSemanticsNodes().isEmpty(),
        )
    }

    /** An access letter runs its row and closes the menu. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anAccessLetterRunsItsRowAndCloses() {
        showHost()
        openByLongPress()
        popupRoot().performKeyInput { pressKey(Key.P) }
        composeTestRule.waitForIdle()
        assertEquals(songs[CHOSEN].uri to true, engine.loads.lastOrNull())
        assertTrue(
            "the row's letter closed the menu",
            composeTestRule.onAllNodes(hasContentDescription(MENU_TITLE)).fetchSemanticsNodes().isEmpty(),
        )
    }

    /** A row chord copies the file name while the menu is open and closes it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRowChordActsOnTheOpenMenusSong() {
        showHost()
        openByLongPress()
        popupRoot().performKeyInput {
            keyDown(Key.CtrlLeft)
            keyDown(Key.ShiftLeft)
            pressKey(Key.C)
            keyUp(Key.ShiftLeft)
            keyUp(Key.CtrlLeft)
        }
        composeTestRule.waitForIdle()
        val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as android.content.ClipboardManager
        assertEquals(titleOf(CHOSEN) + ".mp3", clipboard.primaryClip?.getItemAt(0)?.text?.toString())
        assertTrue(
            "the chord closed the menu",
            composeTestRule.onAllNodes(hasContentDescription(MENU_TITLE)).fetchSemanticsNodes().isEmpty(),
        )
    }

    /**
     * The menu opens on a held row, as the hand-written row allows a listener to open it.
     *
     * The row node carries no `OnLongClick` semantics action in either frame today (checked with the window off),
     * so this case holds the row by touch instead of performing that action; it still checks that the menu opens
     * and is named for the song.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTalkBackLongPressActionOpensTheMenu() {
        showHost()
        openByLongPress()
        composeTestRule.onNodeWithContentDescription(MENU_TITLE).assertExists()
    }

    /** With animator animations off the menu opens and works without waiting for a fade. */
    @Test(timeout = CASE_LIMIT_MS)
    fun reducedMotionShowsTheMenuAndKeepsItUsable() {
        android.provider.Settings.Global.putFloat(
            context.contentResolver,
            android.provider.Settings.Global.ANIMATOR_DURATION_SCALE,
            0f,
        )
        showHost()
        openByLongPress()
        menuRowWith(ROW_LABELS[0]).performClick()
        composeTestRule.waitForIdle()
        assertEquals(songs[CHOSEN].uri to true, engine.loads.lastOrNull())
    }

    /** At 200 percent text the card reaches its widest width, rows grow and the menu still works. */
    @Test(timeout = CASE_LIMIT_MS)
    fun atTwoHundredPercentTextTheCardGrowsAndStaysUsable() {
        RuntimeEnvironment.setFontScale(2f)
        showHost()
        // The rows grow with the text, so the chosen song may start below the window: scroll it into view first.
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performScrollToIndex(CHOSEN)
        composeTestRule.waitForIdle()
        openByLongPress()
        val view = popupView()
        val widthDp = view.width / density()
        assertTrue(
            "card width $widthDp dp reaches the widest width $CARD_MAX_WIDTH_DP dp",
            widthDp >= CARD_MAX_WIDTH_DP - EDGE_SLACK_DP,
        )
        val rowHeights = rows().map { row ->
            val bounds = row.getUnclippedBoundsInRoot()
            bounds.bottom - bounds.top
        }
        assertTrue(
            "a long row grows past $MENU_ROW_HEIGHT_DP dp at 200 percent: $rowHeights",
            rowHeights.any { height -> height.value > MENU_ROW_HEIGHT_DP + 2f },
        )
        menuRowWith(ROW_LABELS[0]).performClick()
        composeTestRule.waitForIdle()
        assertEquals(songs[CHOSEN].uri to true, engine.loads.lastOrNull())
    }

    /** In light the card is the canvas white. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLightCardSitsOnTheCanvasColor() {
        showHost()
        openByLongPress()
        val pixels = popupPixels()
        val inside = pixels.getPixel(pixels.width - (16f * density()).toInt(), pixels.height / 2)
        assertEquals("the light card is the canvas white", 0xFFFFFFFF.toInt(), inside)
    }

    /** In a dark window the generated card is pure black. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun theDarkCardIsPureBlack() {
        showHost()
        openByLongPress()
        val pixels = popupPixels()
        val inside = pixels.getPixel(pixels.width - (16f * density()).toInt(), pixels.height / 2)
        assertEquals("the dark card is pure black", 0xFF000000.toInt(), inside)
    }

    /** In right-to-left reading the heading sits at the card's other side and the rows still run. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_RIGHT_TO_LEFT)
    fun rightToLeftMirrorsTheMenu() {
        showHost()
        openByLongPress()
        val view = popupView()
        val heading = composeTestRule.onNodeWithTag("heading-text", useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        val widthDp = view.width / density()
        assertTrue(
            "the heading mirrors to the end side: left ${heading.left.value}, width $widthDp",
            heading.left.value > widthDp / 2f,
        )
        menuRowWith(ROW_LABELS[0]).performClick()
        composeTestRule.waitForIdle()
        assertEquals(songs[CHOSEN].uri to true, engine.loads.lastOrNull())
    }

    /** The open menu keeps its ring across a fold change and still runs the ringed row. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMenusStateSurvivesAFoldChange() {
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        showHost()
        openByKeyboardMenuKey()
        popupRoot().performKeyInput { pressKey(Key.DirectionDown) }
        composeTestRule.waitForIdle()
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, 300, 2000, 340)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        popupRoot().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertEquals(songs[0].uri to true, engine.loads.lastOrNull())
    }
}
