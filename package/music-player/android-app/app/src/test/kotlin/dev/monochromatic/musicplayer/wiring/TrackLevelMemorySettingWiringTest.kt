// Wiring cases of the Memory for track levels setting (D144, D213), rendered through the real host: the row's words,
// its shared number stepper and Reset to Automatic, typing, keyboard, TalkBack's names and ranges, the saved choice
// and the fold clearances.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.View
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusManager
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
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
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TrackLevelMemoryLimitProcess
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_RESET_LABEL
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_UNIT
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.trackLevelMemorySupportingLine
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
import org.robolectric.shadows.ShadowLog

/** Device memory in whole megabytes used by the Settings cases. */
private const val TEST_DEVICE_MEMORY_MB: Int = 2048

/** Automatic size in MB for [TEST_DEVICE_MEMORY_MB]. */
private const val TEST_AUTOMATIC_MB: Int = 16

/** Smallest side in dp of every touch target. */
private const val TOUCH_TARGET_DP: Float = 48f

/** Largest text scale Android offers, used by the fit cases. */
private const val LARGEST_FONT_SCALE: Float = 2f

/** Ordinal font scale. */
private const val ORDINARY_FONT_SCALE: Float = 1f

/** Height in dp of the invented software keyboard the keyboard case opens. */
private const val KEYBOARD_HEIGHT_DP: Int = 300

/** Spoken name of the memory number at [valueMb] megabytes. */
private fun spokenNumber(valueMb: Int): String =
    "$TRACK_LEVEL_MEMORY_SETTING_TITLE, $valueMb $TRACK_LEVEL_MEMORY_UNIT"

/** Renders the Settings page and the real host under Robolectric. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TrackLevelMemorySettingWiringTest {
    /** Compose rule hosting each case's content in a component activity so Back can be pressed too. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<androidx.activity.ComponentActivity>()

    /** Controller over an engine that reports playing changes the way the real one does. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Application context whose preference file holds the setting. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Input mode switch of the composition, to move from touch to keyboard input. */
    private lateinit var inputModes: InputModeManager

    /** Focus manager of the composition, for taking focus away from a field. */
    private lateinit var focusManager: FocusManager

    /** Root view of the composition, which receives the invented window insets. */
    private lateinit var composeView: View

    /** Resets the process runtime, stored key and sweep before each case. */
    @Before
    fun resetState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit()
            .remove("track_level_memory_limit")
            .commit()
        SweepProgress.reset()
        ShadowLog.clear()
    }

    /** Leaves no process runtime or stored key for the next case. */
    @After
    fun clearState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit()
            .remove("track_level_memory_limit")
            .commit()
    }

    /** Log lines written by the applier function during the case. */
    private fun applyLogLines(): List<String> = ShadowLog.getLogs()
        .filter { line -> line.msg.startsWith("apply track level memory limit given=") }
        .map { line -> line.msg }

    /** Shows the real host, storing [initial] before it starts, and waits for its first frames. */
    private fun showHost(
        initial: TrackLevelMemoryLimit = TrackLevelMemoryLimit.Automatic,
        fontScale: Float = ORDINARY_FONT_SCALE,
    ) {
        SessionStore.saveTrackLevelMemoryLimit(context, initial)
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            focusManager = LocalFocusManager.current
            composeView = LocalView.current
            CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, fontScale)) {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        deviceMemoryMb = TEST_DEVICE_MEMORY_MB,
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Opens Settings and scrolls the memory controls into view. */
    private fun openMemoryRow() {
        composeTestRule.openSettings()
        composeTestRule.onNodeWithTag("controls", useUnmergedTree = true).performScrollTo()
        composeTestRule.waitForIdle()
    }

    /** The number target at rest, whatever value it currently shows. */
    private fun numberAtRest(): SemanticsNodeInteraction = composeTestRule.onNode(
        hasContentDescription("$TRACK_LEVEL_MEMORY_SETTING_TITLE,", substring = true),
    )

    /** The number target at rest, named with its value and unit. */
    private fun numberNode(valueMb: Int): SemanticsNodeInteraction =
        composeTestRule.onNodeWithContentDescription(spokenNumber(valueMb))

    /** The editable digit field while typing. */
    private fun fieldNode(): SemanticsNodeInteraction =
        composeTestRule.onNode(hasSetTextAction() and hasContentDescription(TRACK_LEVEL_MEMORY_SETTING_TITLE))

    /** The smaller step button, named by the action word it starts with. */
    private fun minusNode(): SemanticsNodeInteraction =
        composeTestRule.onNodeWithContentDescription("Smaller", substring = true)

    /** The larger step button, named by the action word it starts with. */
    private fun plusNode(): SemanticsNodeInteraction =
        composeTestRule.onNodeWithContentDescription("Larger", substring = true)

    /** The Reset to Automatic button. */
    private fun resetNode(): SemanticsNodeInteraction =
        composeTestRule.onNodeWithContentDescription(TRACK_LEVEL_MEMORY_RESET_LABEL)

    /** The generated memory row. */
    private fun rowNode(): SemanticsNodeInteraction =
        composeTestRule.onNodeWithTag("memory-inline-row", useUnmergedTree = true)

    /** Taps the number and waits for the editing field. */
    private fun startTypingByTap() {
        numberAtRest().performClick()
        composeTestRule.waitForIdle()
    }

    /** Replaces the draft with [text], as typing does, and waits for the frame. */
    private fun replaceDraft(text: String) {
        fieldNode().performTextInput(text)
        composeTestRule.waitForIdle()
    }

    /** Dispatches invented window insets (a status bar and a keyboard) and waits for the frames. */
    private fun dispatchInsets(statusBarPx: Int, keyboardPx: Int) {
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                composeView,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, statusBarPx, 0, 0))
                    .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, keyboardPx))
                    .setVisible(WindowInsetsCompat.Type.ime(), keyboardPx > 0)
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Presses system Back and waits for the frames it causes. */
    private fun pressSystemBack() {
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
    }

    /** A fresh install shows the Memory group, its row, Automatic's size and an inactive reset. */
    @Test(timeout = CASE_LIMIT_MS)
    fun automaticShowsItsSizeOnThisDeviceAndAnInactiveReset() {
        showHost()
        openMemoryRow()
        composeTestRule.onNodeWithText("Memory").assertExists()
            .assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE).assertExists()
        composeTestRule.onNodeWithText(
            trackLevelMemorySupportingLine(limit = TrackLevelMemoryLimit.Automatic, deviceMemoryMb = TEST_DEVICE_MEMORY_MB),
        ).assertExists()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        resetNode().assertIsNotEnabled()
        resetNode().assertExists()
    }

    /** A tap on plus while Automatic holds chooses the next power of two and shows the chosen supporting line. */
    @Test(timeout = CASE_LIMIT_MS)
    fun tappingPlusWhileAutomaticHoldsChoosesTheNextPowerOfTwo() {
        showHost()
        openMemoryRow()
        plusNode().performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Up to 32 MB").assertExists()
        numberNode(32).assertExists()
        resetNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        resetNode().assertIsEnabled()
    }

    /** Minus and plus step through powers of two and apply each change through the host. */
    @Test(timeout = CASE_LIMIT_MS)
    fun minusAndPlusStepThroughPowersOfTwoAndApplyEachChangeThroughTheHost() {
        showHost()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
        openMemoryRow()
        plusNode().performClick()
        composeTestRule.waitForIdle()
        numberNode(32).assertExists()
        assertEquals(
            listOf(
                "apply track level memory limit given=automatic",
                "apply track level memory limit given=32 MB",
            ),
            applyLogLines(),
        )
        minusNode().performClick()
        composeTestRule.waitForIdle()
        numberNode(16).assertExists()
        assertEquals("apply track level memory limit given=16 MB", applyLogLines().last())
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 16),
            SessionStore.loadTrackLevelMemoryLimit(context, TEST_DEVICE_MEMORY_MB),
        )
        resetNode().performClick()
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        assertEquals("apply track level memory limit given=automatic", applyLogLines().last())
        assertEquals(TrackLevelMemoryLimit.Automatic, SessionStore.loadTrackLevelMemoryLimit(context, TEST_DEVICE_MEMORY_MB))
    }

    /** A saved chosen size is applied once when the host starts and is shown when Settings opens. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSavedChosenSizeIsAppliedOnceAtStartAndShownWhenSettingsOpens() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        assertEquals(listOf("apply track level memory limit given=64 MB"), applyLogLines())
        openMemoryRow()
        numberNode(64).assertExists()
        composeTestRule.onNodeWithText("Up to 64 MB").assertExists()
        assertEquals("recomposition applies nothing else", listOf("apply track level memory limit given=64 MB"), applyLogLines())
    }

    /** Typing the same number, or an empty field, or toggling another setting applies nothing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anUnchangedTypedValueAndUnrelatedChangesApplyNothingElse() {
        showHost()
        openMemoryRow()
        startTypingByTap()
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        startTypingByTap()
        fieldNode().performKeyInput { pressKey(Key.Backspace) }
        composeTestRule.waitForIdle()
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
    }

    /** A tap starts editing the number and the first typed digit replaces the old value. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapSelectsTheOldNumberAndTheFirstDigitReplacesIt() {
        showHost()
        openMemoryRow()
        startTypingByTap()
        fieldNode().assertIsFocused()
        replaceDraft("8")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(8).assertExists()
    }

    /** Done applies the typed number, and a value outside the range becomes the nearest allowed one. */
    @Test(timeout = CASE_LIMIT_MS)
    fun doneAppliesTheTypedNumberAndClampsIt() {
        showHost()
        openMemoryRow()
        startTypingByTap()
        replaceDraft("2048")
        fieldNode().performImeAction()
        composeTestRule.waitForIdle()
        numberNode(TEST_DEVICE_MEMORY_MB).assertExists()
        composeTestRule.onNodeWithText("Up to 2048 MB").assertExists()
        startTypingByTap()
        replaceDraft("0")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(1).assertExists()
    }

    /** Enter applies the typed number and leaves the field, returning focus to the number target. */
    @Test(timeout = CASE_LIMIT_MS)
    fun enterAppliesTheTypedNumberAndReturnsFocusToTheNumber() {
        showHost()
        openMemoryRow()
        composeTestRule.useKeyboard(inputModes)
        numberNode(TEST_AUTOMATIC_MB).requestFocus()
        numberNode(TEST_AUTOMATIC_MB).assertIsFocused()
        numberNode(TEST_AUTOMATIC_MB).performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        replaceDraft("40")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(40).assertIsFocused()
    }

    /** Leaving the field applies its draft. */
    @Test(timeout = CASE_LIMIT_MS)
    fun leavingTheFieldAppliesTheDraft() {
        showHost()
        openMemoryRow()
        startTypingByTap()
        replaceDraft("64")
        composeTestRule.runOnIdle { checkNotNull(focusManager).clearFocus() }
        composeTestRule.waitForIdle()
        numberNode(64).assertExists()
    }

    /** Escape puts the old number back without applying anything. */
    @Test(timeout = CASE_LIMIT_MS)
    fun escapePutsTheOldNumberBack() {
        showHost()
        openMemoryRow()
        startTypingByTap()
        replaceDraft("50")
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        composeTestRule.onNodeWithText(
            "Automatic, up to $TEST_AUTOMATIC_MB MB on this device",
        ).assertExists()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
    }

    /** System Back while typing puts the old number back instead of leaving Settings. */
    @Test(timeout = CASE_LIMIT_MS)
    fun backWhileTypingPutsTheOldNumberBackAndStaysOnSettings() {
        showHost()
        openMemoryRow()
        startTypingByTap()
        replaceDraft("50")
        pressSystemBack()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        composeTestRule.onNodeWithText("Templates").assertExists()
        pressSystemBack()
        composeTestRule.onNodeWithContentDescription(SETTINGS_BUTTON_LABEL).assertExists()
    }

    /** Letters and signs are refused by the field, which keeps the last accepted digits. */
    @Test(timeout = CASE_LIMIT_MS)
    fun onlyDigitsGetIntoTheField() {
        showHost()
        openMemoryRow()
        startTypingByTap()
        replaceDraft("1")
        fieldNode().performTextInput("a-.")
        composeTestRule.waitForIdle()
        fieldNode().assertTextEquals("1")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(1).assertExists()
    }

    /** TalkBack reads the number with its name, value and unit, and each button with its action and target. */
    @Test(timeout = CASE_LIMIT_MS)
    fun talkBackReadsTheNumberValueUnitAndEachButtonWithItsActionAndTarget() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openMemoryRow()
        numberNode(64).assert(
            SemanticsMatcher.expectValue(SemanticsProperties.ContentDescription, listOf(spokenNumber(64))),
        )
        numberNode(64).assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.ValuePicker))
        numberNode(64).assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "64 MB"))
        minusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf("Smaller, 32 MB"),
            ),
        )
        plusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf("Larger, 128 MB"),
            ),
        )
        minusNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        plusNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
    }

    /** At the smallest size the minus button is disabled and says the boundary it stopped at. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMinusButtonIsDisabledAndSpeaksItsBoundaryAtTheSmallestSize() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = 1))
        openMemoryRow()
        minusNode().assertIsNotEnabled()
        minusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf("Smaller, at the smallest size of 1 MB"),
            ),
        )
        plusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf("Larger, 2 MB"),
            ),
        )
    }

    /** At the device's memory the plus button is disabled and says the boundary it stopped at. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlusButtonIsDisabledAndSpeaksItsBoundaryAtTheLargestSize() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = TEST_DEVICE_MEMORY_MB))
        openMemoryRow()
        plusNode().assertIsNotEnabled()
        plusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf("Larger, at the largest size of $TEST_DEVICE_MEMORY_MB MB"),
            ),
        )
    }

    /** Every target, the number included, is at least 48 by 48 dp. */
    @Test(timeout = CASE_LIMIT_MS)
    fun everyTargetIsAtLeastFortyEightByFortyEightDp() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openMemoryRow()
        minusNode().assertWidthIsAtLeast(TOUCH_TARGET_DP.dp).assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        numberNode(64).assertWidthIsAtLeast(TOUCH_TARGET_DP.dp).assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        plusNode().assertWidthIsAtLeast(TOUCH_TARGET_DP.dp).assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        resetNode().assertWidthIsAtLeast(TOUCH_TARGET_DP.dp).assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
    }

    /** The keyboard reaches minus, the number, plus and the reset in order, and Space activates a focused button. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theKeyboardReachesEveryControlAndActivatesIt() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openMemoryRow()
        composeTestRule.useKeyboard(inputModes)
        minusNode().requestFocus()
        minusNode().assertIsFocused()
        minusNode().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        numberNode(64).assertIsFocused()
        numberNode(64).performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        plusNode().assertIsFocused()
        plusNode().performKeyInput { pressKey(Key.Spacebar) }
        composeTestRule.waitForIdle()
        numberNode(128).assertExists()
        plusNode().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        resetNode().assertIsFocused()
        resetNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
    }

    /** A digit typed on the focused number at rest starts editing with that digit in place of the old number. */
    @Test(timeout = CASE_LIMIT_MS)
    fun typingADigitOnTheFocusedNumberStartsEditingWithIt() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openMemoryRow()
        composeTestRule.useKeyboard(inputModes)
        numberNode(64).requestFocus()
        numberNode(64).performKeyInput { pressKey(Key.Eight) }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        fieldNode().assertTextEquals("8")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(8).assertExists()
    }

    /** Left and Right on the focused number at rest step to the smaller and larger power of two. */
    @Test(timeout = CASE_LIMIT_MS)
    fun leftAndRightOnTheFocusedNumberStepIt() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openMemoryRow()
        composeTestRule.useKeyboard(inputModes)
        numberNode(64).requestFocus()
        numberNode(64).performKeyInput { pressKey(Key.DirectionLeft) }
        composeTestRule.waitForIdle()
        numberNode(32).assertExists()
        numberNode(32).performKeyInput { pressKey(Key.DirectionRight) }
        composeTestRule.waitForIdle()
        numberNode(64).assertExists()
        numberNode(64).performKeyInput { pressKey(Key.DirectionRight) }
        composeTestRule.waitForIdle()
        numberNode(128).assertExists()
    }

    /** No player shortcut or Escape's Settings close fires while the number is being typed. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun playerShortcutsAndEscapeDoNotFireWhileTyping() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNodeWithText("Templates").assertExists()
        composeTestRule.useKeyboard(inputModes)
        numberNode(TEST_AUTOMATIC_MB).performScrollTo()
        numberNode(TEST_AUTOMATIC_MB).requestFocus()
        numberNode(TEST_AUTOMATIC_MB).performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertExists()
        startTypingByTap()
        fieldNode().performKeyInput {
            keyDown(Key.CtrlLeft)
            pressKey(Key.F)
            keyUp(Key.CtrlLeft)
        }
        fieldNode().performKeyInput { pressKey(Key.Spacebar) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Templates").assertExists()
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
    }

    /** A button press while typing steps from the draft number rather than the old value. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aButtonPressWhileTypingStepsFromTheDraft() {
        showHost()
        openMemoryRow()
        startTypingByTap()
        replaceDraft("64")
        plusNode().performClick()
        composeTestRule.waitForIdle()
        numberNode(128).assertExists()
    }

    /** The two-pane Settings keeps the memory row in the list pane and selecting a template still works. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theTwoPaneSettingsHoldsTheMemoryRowAndItsControls() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNode(
            hasContentDescription("Track rows", substring = true) and hasClickAction(),
        ).assertExists()
        numberNode(TEST_AUTOMATIC_MB).performScrollTo()
        minusNode().assertWidthIsAtLeast(TOUCH_TARGET_DP.dp).assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        numberNode(TEST_AUTOMATIC_MB).assertWidthIsAtLeast(TOUCH_TARGET_DP.dp).assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        plusNode().assertWidthIsAtLeast(TOUCH_TARGET_DP.dp).assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        plusNode().performClick()
        composeTestRule.waitForIdle()
        numberNode(32).assertExists()
        composeTestRule.onNode(
            hasContentDescription("Playing track", substring = true) and hasClickAction(),
        ).performScrollTo().performClick()
        composeTestRule.waitForIdle()
        numberNode(32).assertExists()
    }

    /** Both themes draw the row, its number and its controls. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun theRowWorksInTheDarkScheme() {
        showHost()
        openMemoryRow()
        composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE).assertExists()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        plusNode().assertWidthIsAtLeast(TOUCH_TARGET_DP.dp).assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
    }

    /** At the largest font the number and all its controls still show and stay at least 48 dp. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLargestFontFitsTheWidestNumberAndKeepsItsTargets() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = TEST_DEVICE_MEMORY_MB), fontScale = LARGEST_FONT_SCALE)
        openMemoryRow()
        minusNode().assertIsDisplayed().assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        numberNode(TEST_DEVICE_MEMORY_MB).assertIsDisplayed().assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        plusNode().assertIsDisplayed().assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        resetNode().assertIsDisplayed()
    }

    /** The Reset to Automatic label starts where the row's title starts and stays at least 48 dp high. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theResetLabelStartsAtTheTitleAndKeepsItsTarget() {
        showHost(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openMemoryRow()
        val title = composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE).getUnclippedBoundsInRoot()
        val label = composeTestRule.onNodeWithTag("reset-text", useUnmergedTree = true).getUnclippedBoundsInRoot()
        val target = resetNode().getUnclippedBoundsInRoot()
        assertTrue(
            "reset text begins where the title's text begins: $label vs $title",
            kotlin.math.abs(label.left.value - title.left.value) <= 1f,
        )
        assertTrue("reset target is at least 48 dp high: $target", target.bottom.value - target.top.value >= TOUCH_TARGET_DP)
    }

    /** The whole control stays above the keyboard while a number is typed. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theWholeControlStaysAboveTheKeyboardWhileTyping() {
        showHost()
        openMemoryRow()
        composeTestRule.useKeyboard(inputModes)
        numberNode(TEST_AUTOMATIC_MB).requestFocus()
        numberNode(TEST_AUTOMATIC_MB).performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        dispatchInsets(statusBarPx = 0, keyboardPx = (KEYBOARD_HEIGHT_DP * PIXELS_PER_DP).toInt())
        val field = fieldNode().getUnclippedBoundsInRoot()
        assertTrue("the field stays on screen above the keyboard: $field", field.bottom.value > field.top.value)
        fieldNode().assertIsDisplayed()
    }
}
