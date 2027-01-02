// Wiring cases of the Text size row and page (D215), rendered through the real host under Robolectric: opening the
// generated page, stepping, typing, Done, limits, reset, leaving with a half typed number, system Back, right to left,
// reduced motion and 200 percent text.

// What:     `package ...wiring` places this Robolectric Compose test beside the other rendered app tests.
// Why:      The real player host draws the Settings row and the generated Text size page.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Rect as AndroidRect
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Title of the Settings row and of the page, as a listener reads it. */
private const val TEXT_SIZE_ROW_TITLE: String = "Text size"

/** Spoken name of the page's Back target, as TalkBack hears it. */
private const val TEXT_SIZE_BACK_NAME: String = "Back to Settings"

/** Four stored keys shared with the desktop session file. */
private const val KEY_PANE_TITLE: String = "text_size_pane_title_px"
private const val KEY_GROUP_HEADING: String = "text_size_group_heading_px"
private const val KEY_FOLDER_NAME: String = "text_size_folder_name_px"
private const val KEY_TRACK_TITLE: String = "text_size_track_title_px"

/** Default sizes the Android app drew before the setting existed. */
private const val DEFAULT_PANE_TITLE_SP: Int = 22
private const val DEFAULT_GROUP_HEADING_SP: Int = 22
private const val DEFAULT_FOLDER_NAME_SP: Int = 16
private const val DEFAULT_TRACK_TITLE_SP: Int = 16

/** Limits of every stepper. */
private const val MINIMUM_SP: Int = 10
private const val MAXIMUM_SP: Int = 32

/** Row labels in page order. */
private const val PANE_TITLE_LABEL: String = "Pane titles"
private const val GROUP_HEADING_LABEL: String = "Group heading letter"
private const val FOLDER_NAME_LABEL: String = "Folder names"
private const val TRACK_TITLE_LABEL: String = "Track titles"

/** Smallest side of a touch target. */
private val TOUCH_TARGET = 48.dp

/** Returns the words the Settings row speaks for the four sizes. */
private fun spokenSummary(
    pane: Int = DEFAULT_PANE_TITLE_SP,
    group: Int = DEFAULT_GROUP_HEADING_SP,
    folder: Int = DEFAULT_FOLDER_NAME_SP,
    track: Int = DEFAULT_TRACK_TITLE_SP,
): String = "$PANE_TITLE_LABEL $pane sp, $GROUP_HEADING_LABEL $group sp, $FOLDER_NAME_LABEL $folder sp, $TRACK_TITLE_LABEL $track sp"

/** Renders the real host and checks the Text size row and page through what a listener meets. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TextSizeWiringTest {
    /** Hosts the content in an activity whose lifecycle the cases move. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context whose preference file holds the four sizes. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a fake engine. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Reading direction of the composition, changed by the wide edge case. */
    private val pageDirection = mutableStateOf(LayoutDirection.Ltr)

    /** System text scale of the composition, changed by the wide edge case. */
    private val pageFontScale = mutableStateOf(1f)

    /** Input mode switch of the composition. */
    private lateinit var inputModes: InputModeManager

    /** Focus manager of the composition, used to leave the editing field. */
    private lateinit var focusManager: androidx.compose.ui.focus.FocusManager

    /** Clears the four stored sizes and the motion scale after each case. */
    @After
    fun clearState() {
        clearStoredSizes()
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
    }

    /** A fresh install: the four settings keys are absent and the library is idle. */
    @Before
    fun freshInstall() {
        clearStoredSizes()
        SweepProgress.reset()
    }

    /** Removes the four stored text size keys from the settings preference file. */
    private fun clearStoredSizes() {
        prefs().edit().remove(KEY_PANE_TITLE).remove(KEY_GROUP_HEADING).remove(KEY_FOLDER_NAME)
            .remove(KEY_TRACK_TITLE).commit()
    }

    /** The settings preference file the four keys live in. */
    private fun prefs() = context.getSharedPreferences("settings", Context.MODE_PRIVATE)

    /** Writes stored sizes straight into the preference file before the host starts. */
    private fun storeSizes(
        pane: Int = DEFAULT_PANE_TITLE_SP,
        group: Int = DEFAULT_GROUP_HEADING_SP,
        folder: Int = DEFAULT_FOLDER_NAME_SP,
        track: Int = DEFAULT_TRACK_TITLE_SP,
    ) {
        prefs().edit().putInt(KEY_PANE_TITLE, pane).putInt(KEY_GROUP_HEADING, group)
            .putInt(KEY_FOLDER_NAME, folder).putInt(KEY_TRACK_TITLE, track).commit()
    }

    /** Shows the host at [direction] and [fontScale]. */
    private fun showHost(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
    ) {
        pageDirection.value = direction
        pageFontScale.value = fontScale
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            focusManager = LocalFocusManager.current
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, pageFontScale.value),
                LocalLayoutDirection provides pageDirection.value,
            ) {
                playerTheme {
                    playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The Text size row of the Settings list. */
    private fun rowNode(): SemanticsNodeInteraction = composeTestRule.onNode(
        hasContentDescription(TEXT_SIZE_ROW_TITLE) and hasClickAction(),
    )

    /** Opens Settings and the Text size page at [direction] and [fontScale]. */
    private fun openPage(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
    ) {
        showHost(direction = direction, fontScale = fontScale)
        composeTestRule.openSettings()
        rowNode().performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** The number target of a row at rest, named by its label and shown value. */
    private fun numberNode(label: String, valueSp: Int): SemanticsNodeInteraction =
        composeTestRule.onNode(hasContentDescription("$label, $valueSp sp"))

    /** The minus button of a row. */
    private fun minusNode(label: String): SemanticsNodeInteraction =
        composeTestRule.onNode(hasContentDescription("Smaller $label"))

    /** The plus button of a row. */
    private fun plusNode(label: String): SemanticsNodeInteraction =
        composeTestRule.onNode(hasContentDescription("Larger $label"))

    /** The Reset text sizes row target. */
    private fun resetNode(): SemanticsNodeInteraction =
        composeTestRule.onNode(hasContentDescription("Reset text sizes"))

    /** The one editable field while a number is being typed. */
    private fun fieldNode(): SemanticsNodeInteraction =
        composeTestRule.onNode(hasSetTextAction())

    /** Makes the window report [reports] from the platform layout tracker. */
    private fun reportFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
    }

    /** Presses system Back and waits for the frames it causes. */
    private fun pressSystemBack() {
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
    }

    /** Starts editing a row's number by tapping its cell. */
    private fun startTyping(label: String, valueSp: Int) {
        numberNode(label, valueSp).performClick()
        composeTestRule.waitForIdle()
    }

    @Test
    fun theRowOpensTheGeneratedPageAndBackReturns() {
        openPage()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertIsDisplayed()
        numberNode(GROUP_HEADING_LABEL, DEFAULT_GROUP_HEADING_SP).assertIsDisplayed()
        numberNode(FOLDER_NAME_LABEL, DEFAULT_FOLDER_NAME_SP).assertIsDisplayed()
        numberNode(TRACK_TITLE_LABEL, DEFAULT_TRACK_TITLE_SP).assertIsDisplayed()
        composeTestRule.onNodeWithContentDescription(TEXT_SIZE_BACK_NAME).performClick()
        composeTestRule.waitForIdle()
        rowNode().assertExists()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertDoesNotExist()
    }

    /** The Reset row is the page's last row: at double text it stands whole in view after scrolling to it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLastRowStaysWholeInViewAtDoubleText() {
        openPage(fontScale = 2f)
        resetNode().performScrollTo()
        assertWholeInView(resetNode())
    }

    /** The same last row, whole in view beside the Settings list in the wide layout. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theLastRowStaysWholeInViewBesideTheListAtDoubleText() {
        openPage(fontScale = 2f)
        resetNode().performScrollTo()
        assertWholeInView(resetNode())
    }

    @Test
    fun theGeneratedPageIsBuiltOnlyWhenOpened() {
        showHost()
        composeTestRule.openSettings()
        rowNode().performScrollTo()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertDoesNotExist()
        rowNode().performClick()
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertExists()
    }

    @Test
    fun theKeyboardStepsTheNumberStartsTypingAndMovesOnWithTab() {
        openPage()
        composeTestRule.useKeyboard(inputModes)
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).requestFocus()
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertIsFocused()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).performKeyInput {
            pressKey(Key.DirectionLeft)
        }
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP - 1).assertIsDisplayed()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP - 1).performKeyInput {
            pressKey(Key.DirectionRight)
        }
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertIsDisplayed()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).performKeyInput {
            pressKey(Key.Enter)
        }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertIsFocused()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        plusNode(PANE_TITLE_LABEL).assertIsFocused()
    }

    @Test
    fun aPlusPressChangesOneSizeSavesItAndResetPutsAllBack() {
        openPage()
        plusNode(TRACK_TITLE_LABEL).performClick()
        composeTestRule.waitForIdle()
        numberNode(TRACK_TITLE_LABEL, DEFAULT_TRACK_TITLE_SP + 1).assertIsDisplayed()
        assertEquals(DEFAULT_TRACK_TITLE_SP + 1, prefs().getInt(KEY_TRACK_TITLE, -1))
        assertEquals(DEFAULT_PANE_TITLE_SP, prefs().getInt(KEY_PANE_TITLE, -1))
        resetNode().assertIsEnabled().performClick()
        composeTestRule.waitForIdle()
        numberNode(TRACK_TITLE_LABEL, DEFAULT_TRACK_TITLE_SP).assertIsDisplayed()
        assertEquals(DEFAULT_TRACK_TITLE_SP, prefs().getInt(KEY_TRACK_TITLE, -1))
        resetNode().assertIsNotEnabled()
        composeTestRule.onNodeWithContentDescription(TEXT_SIZE_BACK_NAME).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasContentDescription(spokenSummary(), substring = true)).assertExists()
    }

    @Test
    fun aChangedSizeMakesTheRowSayCustomSizes() {
        openPage()
        plusNode(PANE_TITLE_LABEL).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(TEXT_SIZE_BACK_NAME).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(
            hasContentDescription(spokenSummary(pane = DEFAULT_PANE_TITLE_SP + 1), substring = true),
        ).assertExists()
    }

    @Test
    fun theStepButtonsStopAtTheLimitsAndGoDisabled() {
        storeSizes(pane = MAXIMUM_SP - 1, group = MINIMUM_SP)
        openPage()
        minusNode(GROUP_HEADING_LABEL).assertIsNotEnabled()
        plusNode(GROUP_HEADING_LABEL).assertIsEnabled()
        plusNode(PANE_TITLE_LABEL).assertIsEnabled().performClick()
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, MAXIMUM_SP).assertIsDisplayed()
        plusNode(PANE_TITLE_LABEL).assertIsNotEnabled()
        minusNode(PANE_TITLE_LABEL).assertIsEnabled().performClick()
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, MAXIMUM_SP - 1).assertIsDisplayed()
    }

    @Test
    fun typingAppliesOnDoneClampsAndRefusesLetters() {
        openPage()
        startTyping(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP)
        fieldNode().performTextReplacement("40")
        composeTestRule.waitForIdle()
        fieldNode().performImeAction()
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, MAXIMUM_SP).assertIsDisplayed()
        assertEquals(MAXIMUM_SP, prefs().getInt(KEY_PANE_TITLE, -1))

        startTyping(PANE_TITLE_LABEL, MAXIMUM_SP)
        fieldNode().performTextReplacement("5")
        composeTestRule.waitForIdle()
        fieldNode().performImeAction()
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, MINIMUM_SP).assertIsDisplayed()

        startTyping(PANE_TITLE_LABEL, MINIMUM_SP)
        fieldNode().performTextReplacement("")
        fieldNode().performTextInput("1")
        composeTestRule.waitForIdle()
        fieldNode().performTextInput("a-.")
        composeTestRule.waitForIdle()
        fieldNode().assertTextEquals("1")
        fieldNode().performImeAction()
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, MINIMUM_SP).assertIsDisplayed()
    }

    @Test
    fun leavingTheFieldAppliesTheDraft() {
        openPage()
        startTyping(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP)
        fieldNode().performTextReplacement("18")
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle { focusManager.clearFocus() }
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, 18).assertIsDisplayed()
        assertEquals(18, prefs().getInt(KEY_PANE_TITLE, -1))
    }

    @Test
    fun systemBackWhileTypingRestoresTheOldNumberAndStays() {
        openPage()
        startTyping(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP)
        fieldNode().performTextReplacement("5")
        composeTestRule.waitForIdle()
        pressSystemBack()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertIsDisplayed()
        assertEquals(DEFAULT_PANE_TITLE_SP, prefs().getInt(KEY_PANE_TITLE, DEFAULT_PANE_TITLE_SP))
        pressSystemBack()
        rowNode().assertExists()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assertDoesNotExist()
    }

    @Test
    @Config(qualifiers = INNER_PANEL)
    fun theWidePageFillsTheRightPaneAndAnotherRowAppliesTheOpenDraft() {
        openPage()
        rowNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Selected, true))
        composeTestRule.onNodeWithContentDescription(TEXT_SIZE_BACK_NAME).assertDoesNotExist()
        val listRow = rowNode().fetchSemanticsNode().boundsInRoot
        val number = numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).fetchSemanticsNode().boundsInRoot
        assertTrue("the page stands right of the list row", number.left >= listRow.right)
        startTyping(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP)
        fieldNode().performTextReplacement("25")
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasContentDescription("Track rows", substring = true) and hasClickAction()).performClick()
        composeTestRule.waitForIdle()
        assertEquals(25, prefs().getInt(KEY_PANE_TITLE, -1))
        numberNode(PANE_TITLE_LABEL, 25).assertDoesNotExist()
        composeTestRule.onNode(hasContentDescription("Track rows", substring = true) and hasClickAction())
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.Selected, true))
        composeTestRule.onNodeWithText("Fields").assertExists()
    }

    @Test
    fun eachControlSaysWhatItIsAndIsLargeEnoughToHit() {
        openPage()
        val button = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button)
        for (label in listOf(PANE_TITLE_LABEL, GROUP_HEADING_LABEL, FOLDER_NAME_LABEL, TRACK_TITLE_LABEL)) {
            plusNode(label).assert(button).assertHeightIsAtLeast(TOUCH_TARGET)
            minusNode(label).assert(button).assertHeightIsAtLeast(TOUCH_TARGET)
        }
        composeTestRule.onNodeWithContentDescription(TEXT_SIZE_BACK_NAME)
            .assert(button).assertHeightIsAtLeast(TOUCH_TARGET)
        resetNode().assert(button).assertHeightIsAtLeast(TOUCH_TARGET)
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP).assert(
            SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "$DEFAULT_PANE_TITLE_SP sp"),
        )
        val tops = listOf(PANE_TITLE_LABEL, GROUP_HEADING_LABEL, FOLDER_NAME_LABEL, TRACK_TITLE_LABEL).map { label ->
            numberNode(label, if (label == PANE_TITLE_LABEL || label == GROUP_HEADING_LABEL) {
                DEFAULT_PANE_TITLE_SP
            } else {
                DEFAULT_FOLDER_NAME_SP
            }).getUnclippedBoundsInRoot().top.value
        }
        assertEquals("the four rows stand in page order", tops.sorted(), tops)
    }

    @Test
    fun rightToLeftAtTwoHundredPercentTextStillStepsTheSizes() {
        openPage(direction = LayoutDirection.Rtl, fontScale = 2f)
        plusNode(PANE_TITLE_LABEL).performClick()
        composeTestRule.waitForIdle()
        numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP + 1).assertIsDisplayed()
    }

    @Test
    fun reducedMotionPressesTheStepperWithoutAnAnimatedRow() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        openPage()
        plusNode(FOLDER_NAME_LABEL).performClick()
        composeTestRule.waitForIdle()
        numberNode(FOLDER_NAME_LABEL, DEFAULT_FOLDER_NAME_SP + 1).assertIsDisplayed()
    }

    @Test
    fun aSavedSizeIsUsedAtStartAndTheRowStillSaysDefaultsOnlyWhenAllMatch() {
        storeSizes(track = 20)
        openPage()
        numberNode(TRACK_TITLE_LABEL, 20).assertIsDisplayed()
        composeTestRule.onNodeWithContentDescription(TEXT_SIZE_BACK_NAME).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasContentDescription(spokenSummary(track = 20), substring = true)).assertExists()
        assertFalse(prefs().getInt(KEY_TRACK_TITLE, DEFAULT_TRACK_TITLE_SP) == DEFAULT_TRACK_TITLE_SP)
    }

    /** A saved track-title size draws the real track rows at that size. */
    @Test
    fun aSavedTrackTitleSizeIsDrawnOnATrackRow() {
        storeSizes(track = 20)
        controller.openLibrary(alpha(count = 8))
        showHost()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.rowsTitled(titleOf(0)) == 1
        }
        /** Layout result of the first invented track's drawn title. */
        val layout: TextLayoutResult = composeTestRule.drawnTextLayout("title-text", titleOf(0))
        assertEquals(20f, layout.layoutInput.style.fontSize.value)
    }

    /** A lying fold moves every row's number target off its band while the page stays open. */
    @Test
    fun aLyingFoldMovesEveryRowOffItsBand() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        openPage()
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        /** Bounds of the first number target before any fold, in root pixels. */
        val placed = numberNode(PANE_TITLE_LABEL, DEFAULT_PANE_TITLE_SP)
            .getUnclippedBoundsInRoot()
        /** Middle of that target in root pixels, where the reported fold crosses it. */
        val middlePx = ((placed.top + placed.bottom) / 2f).value * density
        /** Top edge in root pixels of the horizontal fold across the middle of the row. */
        val foldTopPx = (middlePx - 12f).toInt()
        /** Bottom edge in root pixels of that fold. */
        val foldBottomPx = (middlePx + 12f).toInt()
        /** The horizontal fold the platform reports across the middle of the row. */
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
        val centreDp = (foldTopPx + foldBottomPx) / 2f / density
        /** The physical crease floor in logical pixels. */
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        /** Half of the taller of the physical floor and the reported fold band in logical pixels. */
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / density) / 2f
        /** Top of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val topDp = floor(centreDp - halfDp)
        /** Bottom of the widened band in logical pixels. */
        val bottomDp = ceil(centreDp + halfDp)
        for (label in listOf(PANE_TITLE_LABEL, GROUP_HEADING_LABEL, FOLDER_NAME_LABEL, TRACK_TITLE_LABEL)) {
            /** Saved or default value of this row. */
            val value = if (label == PANE_TITLE_LABEL || label == GROUP_HEADING_LABEL) {
                DEFAULT_PANE_TITLE_SP
            } else {
                DEFAULT_FOLDER_NAME_SP
            }
            /** Bounds of one number target after the fold arrived. */
            val bounds = numberNode(label, value).getUnclippedBoundsInRoot()
            assertTrue(
                "$label at $bounds lies on the fold band $topDp..$bottomDp",
                bounds.bottom.value <= topDp + 0.5f || bounds.top.value >= bottomDp - 0.5f,
            )
        }
    }

    /** An upright fold keeps the embedded page's controls clear of the crease on both sides. */
    @Test
    @Config(qualifiers = INNER_PANEL)
    fun anUprightFoldKeepsThePageClearOfTheCrease() {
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
        openPage()
        /** Half the total clearance the crease keeps between the panes' text, in pixels. */
        val clearancePx = maxOf(CREASE_FLOOR_WIDTH_PX, creasePx.toFloat()) / 2f
        /** Left edge of every row's number target, in root pixels. */
        val leftmost = listOf(PANE_TITLE_LABEL to DEFAULT_PANE_TITLE_SP, GROUP_HEADING_LABEL to DEFAULT_GROUP_HEADING_SP,
            FOLDER_NAME_LABEL to DEFAULT_FOLDER_NAME_SP, TRACK_TITLE_LABEL to DEFAULT_TRACK_TITLE_SP)
            .minOf { (label, value) -> numberNode(label, value).fetchSemanticsNode().boundsInRoot.left }
        assertTrue(
            "the page starts at $leftmost, inside the crease clearance ${centrePx + clearancePx}",
            leftmost >= centrePx + clearancePx - 1f,
        )
    }

    /** In the wide layout the page title and the page text start at one edge at both text sizes and directions. */
    @Test
    @Config(qualifiers = INNER_PANEL)
    fun theWidePageTextStartsAtItsHeadingEdgeAtBothTextSizesAndDirections() {
        openPage()
        for (direction in listOf(LayoutDirection.Ltr, LayoutDirection.Rtl)) {
            for (scale in listOf(1f, 2f)) {
                pageDirection.value = direction
                pageFontScale.value = scale
                composeTestRule.waitForIdle()
                /** Bounds in dp of the page title. */
                val heading = composeTestRule.onAllNodes(
                    hasText(TEXT_SIZE_ROW_TITLE) and
                        SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
                    useUnmergedTree = true,
                )[0].getUnclippedBoundsInRoot()
                /** Start edge in dp of the page title. */
                val headingStart = startEdge(heading, direction)
                /** Bounds in dp of the first row label. */
                val label = composeTestRule.onAllNodesWithTag("label-line", useUnmergedTree = true)[0]
                    .getUnclippedBoundsInRoot()
                /** Bounds in dp of the reset title. */
                val reset = composeTestRule.onNodeWithTag("reset-title", useUnmergedTree = true)
                    .getUnclippedBoundsInRoot()
                for ((name, bounds) in listOf("row label" to label, "reset title" to reset)) {
                    assertEquals(
                        "$name at $direction and $scale scale",
                        headingStart,
                        startEdge(bounds, direction),
                        PAGE_EDGE_SLACK_DP,
                    )
                }
            }
        }
    }
}
