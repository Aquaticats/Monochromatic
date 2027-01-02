// Wiring cases of the Memory for track levels page (D144, D217), rendered through the real app host under
// Robolectric: the Settings row and generated page, stepping, typing, Back, talks and roles, the fold, right to left,
// reduced motion, 100 and 200 percent text and the software keyboard.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Rect as AndroidRect
import android.provider.Settings
import android.view.View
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
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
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
import dev.monochromatic.musicplayer.TrackLevelMemoryLimitProcess
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_UNIT
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.trackLevelMemoryStepDescription
import dev.monochromatic.musicplayer.liveHeapClasses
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
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow

/** Qualifiers of the unfolded inner panel in the system dark theme. */
private const val INNER_PANEL_DARK: String = "w851dp-h700dp-xxhdpi"

/** Qualifiers of a narrow cover at one pixel per dp. */
private const val NARROW_MDPI: String = "w280dp-h800dp-mdpi"

/** Device memory in whole megabytes used by the cases. */
private const val TEST_DEVICE_MEMORY_MB: Int = 2048

/** Automatic size in MB for [TEST_DEVICE_MEMORY_MB]. */
private const val TEST_AUTOMATIC_MB: Int = 16

/** Height in dp of the invented software keyboard. */
private const val KEYBOARD_HEIGHT_DP: Int = 300

/** Spoken name of the page's Back target. */
private const val BACK_NAME: String = "Back to Settings"

/** Visible and spoken name of the reset row. */
private const val RESET_LABEL: String = "Reset to Automatic"

/** Reset line while Automatic holds the setting. */
private const val RESET_LINE_AUTOMATIC: String = "Automatic is already in use"

/** Reset line while a chosen size holds the setting. */
private fun resetLineChosen(automaticMb: Int): String =
    "Use the automatic limit, up to $automaticMb MB on this device"

/** Spoken text of one memory value in the generated page. */
private fun spokenNumber(valueMb: Int): String =
    "$TRACK_LEVEL_MEMORY_SETTING_TITLE, $valueMb megabytes"

/** Spoken description of one step button's target. */
private fun smallerDescription(targetMb: Int?): String =
    trackLevelMemoryStepDescription(larger = false, targetMb = targetMb, deviceMemoryMb = TEST_DEVICE_MEMORY_MB)

/** Spoken description of one step button's target. */
private fun largerDescription(targetMb: Int?): String =
    trackLevelMemoryStepDescription(larger = true, targetMb = targetMb, deviceMemoryMb = TEST_DEVICE_MEMORY_MB)

/** Renders the real host and checks the Memory for track levels row and page through what a listener meets. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class MemoryWiringTest {
    /** Hosts the content in an activity whose lifecycle the cases move. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context whose preference file holds the setting. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Engine that reports playing changes the way the real one does. */
    private val engine = ReportingAudioEngine()

    /** Controller over a fake engine. */
    private val controller = PlayerController(engine)

    /** Reading direction of the composition, changed by the wide edge case. */
    private val pageDirection = mutableStateOf(LayoutDirection.Ltr)

    /** System text scale of the composition, changed by the wide edge case. */
    private val pageFontScale = mutableStateOf(1f)

    /** Input mode switch of the composition, to move from touch to keyboard input. */
    private lateinit var inputModes: InputModeManager

    /** Focus manager of the composition, used to leave the editing field. */
    private lateinit var focusManager: androidx.compose.ui.focus.FocusManager

    /** Root view of the composition, which receives the invented window insets. */
    private lateinit var composeView: View

    /** Limits the applier function was handed during the case. */
    private val applied: MutableList<TrackLevelMemoryLimit> = mutableListOf()

    /** Restores platform state after each case. */
    @After
    fun clearState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit()
            .remove("track_level_memory_limit").commit()
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        WindowInfoTracker.reset()
    }

    /** Starts each case with no process runtime, no saved memory key and an idle sweep. */
    @Before
    fun resetState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit()
            .remove("track_level_memory_limit").commit()
        applied.clear()
        SweepProgress.reset()
        ShadowLog.clear()
    }

    /** Log lines written by the applier function during the case. */
    private fun applyLogLines(): List<String> = ShadowLog.getLogs()
        .filter { line -> line.msg.startsWith("apply track level memory limit given=") }
        .map { line -> line.msg }

    /** Saves [limit] before the host starts. */
    private fun saveLimit(limit: TrackLevelMemoryLimit) {
        SessionStore.saveTrackLevelMemoryLimit(context, limit)
    }

    /** Shows the real host with a fixed device memory, at [direction] and [fontScale]. */
    private fun showHost(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
    ) {
        pageDirection.value = direction
        pageFontScale.value = fontScale
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            focusManager = LocalFocusManager.current
            composeView = LocalView.current
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, pageFontScale.value),
                LocalLayoutDirection provides pageDirection.value,
            ) {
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

    /** The Memory for track levels row of the Settings list. */
    private fun rowNode(): SemanticsNodeInteraction = composeTestRule.onNode(
        hasContentDescription(TRACK_LEVEL_MEMORY_SETTING_TITLE) and hasClickAction(),
    )

    /** Opens Settings and the Memory for track levels page. */
    private fun openPage(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
    ) {
        showHost(direction = direction, fontScale = fontScale)
        composeTestRule.openSettings()
        rowNode().performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** The number target at rest, named by its label and value. */
    private fun numberNode(valueMb: Int): SemanticsNodeInteraction =
        composeTestRule.onNode(hasContentDescription(spokenNumber(valueMb)))

    /** The smaller step button for a target size. */
    private fun minusNode(targetMb: Int?): SemanticsNodeInteraction =
        composeTestRule.onNode(hasContentDescription(smallerDescription(targetMb)))

    /** The larger step button for a target size. */
    private fun plusNode(targetMb: Int?): SemanticsNodeInteraction =
        composeTestRule.onNode(hasContentDescription(largerDescription(targetMb)))

    /** The Reset to Automatic row target. */
    private fun resetNode(): SemanticsNodeInteraction =
        composeTestRule.onNodeWithContentDescription(RESET_LABEL)

    /** The Back target of the page. */
    private fun backNode(): SemanticsNodeInteraction =
        composeTestRule.onNodeWithContentDescription(BACK_NAME)

    /** The one editable field while typing. */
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

    /** Starts editing the number by tapping its cell. */
    private fun startTyping(valueMb: Int = TEST_AUTOMATIC_MB) {
        numberNode(valueMb).performClick()
        composeTestRule.waitForIdle()
    }

    /** Replaces the whole draft with [text]. */
    private fun replaceWholeDraft(text: String) {
        fieldNode().performTextReplacement(text)
        composeTestRule.waitForIdle()
    }

    /** Dispatches invented window insets (a status bar and a keyboard). */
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

    /** Whether two boxes overlap with a positive area. */
    private fun overlaps(a: DpRect, b: DpRect): Boolean =
        a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top

    /** Whether [inner] lies inside [outer] with no edge outside it. */
    private fun sitsInside(inner: DpRect, outer: DpRect): Boolean =
        inner.left >= outer.left && inner.top >= outer.top && inner.right <= outer.right && inner.bottom <= outer.bottom

    /** Writes the unmerged semantics tree under [label] to the file the run names, to read what a screen reader meets. */
    private fun dumpTree(label: String) {
        // What:     `out` collects each node's id, bounds and full semantics configuration in depth-first order.
        // Why:      The failing assertion says the Text size row is missing after another row opened; the tree shows
        //           whether the Settings list is still drawn, which row stands there and how its words changed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: string[] = [`==== ${label} ====`];
        // ```
        val out = StringBuilder("==== $label ====\n")
        /** Adds [node] and its descendants to [out], indented by [depth]. */
        fun visit(node: SemanticsNode, depth: Int) {
            out.append("  ".repeat(depth))
            out.append("id=${node.id} bounds=${node.boundsInRoot} ")
            out.append(node.config.toString())
            out.append("\n")
            node.children.forEach { child -> visit(child, depth + 1) }
        }
        visit(composeTestRule.onRoot(useUnmergedTree = true).fetchSemanticsNode(), 0)
        /** File the run asked for, or null to print the tree to the test output. */
        val path: String? = System.getenv("TREE_DUMP_PATH")
        if (path == null) {
            println(out.toString())
        } else {
            java.io.File(path).appendText(out.toString())
        }
    }

    @Test
    fun theRowOpensTheGeneratedPageAndBackReturns() {
        openPage()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        composeTestRule.onNodeWithContentDescription(RESET_LINE_AUTOMATIC).assertExists()
        backNode().performClick()
        composeTestRule.waitForIdle()
        rowNode().assertExists()
        numberNode(TEST_AUTOMATIC_MB).assertDoesNotExist()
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
        numberNode(TEST_AUTOMATIC_MB).assertDoesNotExist()
        rowNode().performClick()
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
    }

    // Robolectric shares loaded classes across cases, so count live objects of the page's generated classes instead:
    // none exists until the row opens the page. The shared support states (FocusRing, StateLayer, RowClearOfLyingFold,
    // FocusStop) also belong to the generated player headers, which already stand on the cover before Settings opens.
    @Test
    fun noGeneratedClassOfThePageIsTouchedBeforeThePageOpens() {
        val classesOfThePage: List<String> = listOf(
            "MemoryPageState",
            "Scope_AppWindow_memoryPageState",
            "Element_MemoryPage_0_ResetRowState",
            "MemoryRowState",
            "NumberStepperState",
            "NumberStepButtonState",
            "Scope_NumberStepper_fieldState",
            "Scope_NumberStepper_valueTextState",
            "Scope_NumberStepButton_verticalLayoutState",
        ).map { simple -> "dev.monochromatic.musicplayer.generated.$simple" }
        showHost()
        composeTestRule.openSettings()
        rowNode().performScrollTo()
        val aliveBefore: Map<String, Long> = liveHeapClasses().filterKeys { name -> name in classesOfThePage }
        assertTrue("generated page objects alive before the page opens: $aliveBefore", aliveBefore.isEmpty())
        rowNode().performClick()
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        val aliveAfter: Map<String, Long> = liveHeapClasses()
        assertTrue(
            "opening the page creates its generated state: $aliveAfter",
            // The page's own state in its own frame, or the one the generated window makes from it.
            listOf("MemoryPageState", "Scope_AppWindow_memoryPageState")
                .any { simple -> "dev.monochromatic.musicplayer.generated.$simple" in aliveAfter } &&
                "dev.monochromatic.musicplayer.generated.MemoryRowState" in aliveAfter,
        )
    }

    @Test
    fun automaticShowsItsSizeAndAnInactiveReset() {
        openPage()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        resetNode().assertIsNotEnabled()
        composeTestRule.onNodeWithContentDescription(RESET_LINE_AUTOMATIC).assertExists()
        backNode().performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(
            hasContentDescription("Automatic, up to $TEST_AUTOMATIC_MB MB on this device", substring = true),
        ).assertExists()
    }

    @Test
    fun plusAndMinusStepThroughPowersOfTwoApplyAndSaveAndReset() {
        openPage()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
        plusNode(32).performClick()
        composeTestRule.waitForIdle()
        numberNode(32).assertExists()
        assertEquals("apply track level memory limit given=32 MB", applyLogLines().last())
        composeTestRule.onNodeWithContentDescription(resetLineChosen(TEST_AUTOMATIC_MB)).assertExists()
        minusNode(16).performClick()
        composeTestRule.waitForIdle()
        numberNode(16).assertExists()
        assertEquals("apply track level memory limit given=16 MB", applyLogLines().last())
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 16),
            SessionStore.loadTrackLevelMemoryLimit(context, TEST_DEVICE_MEMORY_MB),
        )
        resetNode().assertIsEnabled().performClick()
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        assertEquals("apply track level memory limit given=automatic", applyLogLines().last())
        assertEquals(
            TrackLevelMemoryLimit.Automatic,
            SessionStore.loadTrackLevelMemoryLimit(context, TEST_DEVICE_MEMORY_MB),
        )
    }

    @Test
    fun aSavedChosenSizeIsAppliedOnceAtStartAndShownWhenSettingsOpens() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = 64))
        showHost()
        assertEquals(listOf("apply track level memory limit given=64 MB"), applyLogLines())
        composeTestRule.openSettings()
        composeTestRule.onNode(hasContentDescription("Up to 64 MB", substring = true)).assertExists()
        rowNode().performScrollTo().performClick()
        composeTestRule.waitForIdle()
        numberNode(64).assertExists()
        composeTestRule.onNodeWithContentDescription(resetLineChosen(TEST_AUTOMATIC_MB)).assertExists()
        assertEquals(
            "recomposition applies nothing else",
            listOf("apply track level memory limit given=64 MB"),
            applyLogLines(),
        )
    }

    /** Typing the unchanged number or an empty field applies nothing else through the host. */
    @Test
    fun typingTheUnchangedNumberOrAnEmptyFieldAppliesNothingElse() {
        openPage()
        startTyping()
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        startTyping()
        fieldNode().performKeyInput { pressKey(Key.Backspace) }
        composeTestRule.waitForIdle()
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
    }

    @Test
    fun theNumberSaysItsNameValueRoleAndStepButtonsSayTheirTargets() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openPage()
        numberNode(64).assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.ValuePicker))
        numberNode(64).assert(
            SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "64 megabytes"),
        )
        minusNode(32).assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        plusNode(128).assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        resetNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
    }

    @Test
    fun theMinusButtonIsDisabledAndSpeaksItsBoundaryAtTheSmallestSize() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = 1))
        openPage()
        minusNode(null).assertIsNotEnabled()
        minusNode(null).assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf("Smaller, at the smallest size of 1 MB"),
            ),
        )
        plusNode(2).assertExists()
    }

    @Test
    fun thePlusButtonIsDisabledAndSpeaksItsBoundaryAtTheLargestSize() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = TEST_DEVICE_MEMORY_MB))
        openPage()
        plusNode(null).assertIsNotEnabled()
        plusNode(null).assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf("Larger, at the largest size of $TEST_DEVICE_MEMORY_MB MB"),
            ),
        )
        minusNode(1024).assertExists()
    }

    @Test
    fun aTapSelectsTheOldNumberAndTheFirstDigitReplacesIt() {
        openPage()
        startTyping()
        fieldNode().assertIsFocused()
        val field = fieldNode().fetchSemanticsNode()
        assertEquals(
            "tap selected the whole old number",
            TextRange(0, TEST_AUTOMATIC_MB.toString().length),
            field.config.getOrNull(SemanticsProperties.TextSelectionRange),
        )
        replaceWholeDraft("8")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(8).assertExists()
    }

    @Test
    fun doneAppliesTheTypedNumberAndClampsIt() {
        openPage()
        startTyping()
        replaceWholeDraft("4096")
        fieldNode().performImeAction()
        composeTestRule.waitForIdle()
        numberNode(TEST_DEVICE_MEMORY_MB).assertExists()
        startTyping(TEST_DEVICE_MEMORY_MB)
        replaceWholeDraft("0")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(1).assertExists()
    }

    @Test
    fun enterAppliesTheTypedNumberAndReturnsFocusToTheNumber() {
        openPage()
        composeTestRule.useKeyboard(inputModes)
        numberNode(TEST_AUTOMATIC_MB).requestFocus()
        numberNode(TEST_AUTOMATIC_MB).assertIsFocused()
        numberNode(TEST_AUTOMATIC_MB).performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        replaceWholeDraft("40")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(40).assertIsFocused()
    }

    @Test
    fun leavingTheFieldAppliesTheDraft() {
        openPage()
        startTyping()
        replaceWholeDraft("64")
        composeTestRule.runOnIdle { focusManager.clearFocus() }
        composeTestRule.waitForIdle()
        numberNode(64).assertExists()
    }

    @Test
    fun escapePutsTheOldNumberBack() {
        openPage()
        startTyping()
        replaceWholeDraft("50")
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        composeTestRule.onNodeWithContentDescription(RESET_LINE_AUTOMATIC).assertExists()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
    }

    @Test
    fun theBackTargetAppliesTheOpenDraftBeforeLeaving() {
        openPage()
        startTyping()
        replaceWholeDraft("25")
        backNode().performClick()
        composeTestRule.waitForIdle()
        rowNode().assertExists()
        composeTestRule.onNode(hasContentDescription("Up to 25 MB", substring = true)).assertExists()
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 25),
            SessionStore.loadTrackLevelMemoryLimit(context, TEST_DEVICE_MEMORY_MB),
        )
    }

    @Test
    fun systemBackWhileTypingRestoresTheOldNumberAndStays() {
        openPage()
        startTyping()
        replaceWholeDraft("50")
        pressSystemBack()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
        pressSystemBack()
        rowNode().assertExists()
        numberNode(TEST_AUTOMATIC_MB).assertDoesNotExist()
    }

    @Test
    fun onlyDigitsGetIntoTheField() {
        openPage()
        startTyping()
        replaceWholeDraft("")
        fieldNode().performTextInput("1")
        composeTestRule.waitForIdle()
        fieldNode().performTextInput("a-.")
        composeTestRule.waitForIdle()
        fieldNode().assertTextEquals("1")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(1).assertExists()
    }

    @Test
    fun aButtonPressWhileTypingStepsFromTheDraft() {
        openPage()
        startTyping()
        replaceWholeDraft("64")
        plusNode(32).performClick()
        composeTestRule.waitForIdle()
        numberNode(128).assertExists()
    }

    @Test
    fun theKeyboardReachesEveryControlAndActivatesIt() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openPage()
        composeTestRule.useKeyboard(inputModes)
        minusNode(32).requestFocus()
        minusNode(32).assertIsFocused()
        minusNode(32).performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        numberNode(64).assertIsFocused()
        numberNode(64).performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        plusNode(128).assertIsFocused()
        plusNode(128).performKeyInput { pressKey(Key.Spacebar) }
        composeTestRule.waitForIdle()
        numberNode(128).assertExists()
        plusNode(256).performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        resetNode().assertIsFocused()
        resetNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
    }

    @Test
    fun typingADigitOnTheFocusedNumberStartsEditingWithIt() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openPage()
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

    @Test
    fun leftAndRightOnTheFocusedNumberStepIt() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openPage()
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

    @Test
    @Config(qualifiers = INNER_PANEL)
    fun playerShortcutsAndEscapeDoNotFireWhileTyping() {
        openPage()
        composeTestRule.useKeyboard(inputModes)
        numberNode(TEST_AUTOMATIC_MB).requestFocus()
        numberNode(TEST_AUTOMATIC_MB).performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        startTyping()
        fieldNode().performKeyInput {
            keyDown(Key.CtrlLeft)
            pressKey(Key.F)
            keyUp(Key.CtrlLeft)
        }
        fieldNode().performKeyInput { pressKey(Key.Spacebar) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        assertFalse("Space in the field did not toggle playback", engine.playing)
        assertTrue("nothing was loaded", engine.loads.isEmpty())
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
    }

    @Test
    fun everyTargetIsAtLeastFortyEightByFortyEightDp() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = 64))
        openPage()
        minusNode(32).assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        numberNode(64).assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        plusNode(128).assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        resetNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        backNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
    }

    @Test
    @Config(qualifiers = NARROW_MDPI)
    fun theNarrowPageAtTwoHundredPercentTextFitsWithoutOverlap() {
        saveLimit(TrackLevelMemoryLimit.Chosen(megabytes = TEST_DEVICE_MEMORY_MB))
        openPage(fontScale = 2f)
        val root = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        val number = numberNode(TEST_DEVICE_MEMORY_MB).getUnclippedBoundsInRoot()
        val minus = minusNode(1024).getUnclippedBoundsInRoot()
        val plus = plusNode(null).getUnclippedBoundsInRoot()
        val reset = resetNode().getUnclippedBoundsInRoot()
        assertFalse("minus and number do not overlap: minus=$minus number=$number", overlaps(minus, number))
        assertFalse("plus and number do not overlap: plus=$plus number=$number", overlaps(plus, number))
        assertFalse("the two buttons do not overlap: minus=$minus plus=$plus", overlaps(minus, plus))
        assertFalse("reset does not overlap the number: reset=$reset number=$number", overlaps(reset, number))
        assertTrue("number inside the screen: number=$number root=$root", sitsInside(number, root))
        assertTrue("minus inside the screen: minus=$minus root=$root", sitsInside(minus, root))
        assertTrue("plus inside the screen: plus=$plus root=$root", sitsInside(plus, root))
        assertTrue("reset inside the screen: reset=$reset root=$root", sitsInside(reset, root))
        numberNode(TEST_DEVICE_MEMORY_MB).assertWidthIsAtLeast(48.dp)
        minusNode(1024).assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        plusNode(null).assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
    }

    @Test
    fun rightToLeftAtTwoHundredPercentTextStillStepsTheSizes() {
        openPage(direction = LayoutDirection.Rtl, fontScale = 2f)
        plusNode(32).performClick()
        composeTestRule.waitForIdle()
        numberNode(32).assertExists()
    }

    @Test
    fun reducedMotionPressesTheStepperWithoutAnAnimatedRow() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        openPage()
        plusNode(32).performClick()
        composeTestRule.waitForIdle()
        numberNode(32).assertExists()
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
                    hasText(TRACK_LEVEL_MEMORY_SETTING_TITLE) and
                        SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
                    useUnmergedTree = true,
                )[0].getUnclippedBoundsInRoot()
                /** Start edge in dp of the page title. */
                val headingStart = startEdge(heading, direction)
                /** Bounds in dp of the page's row label. */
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

    @Test
    fun aLyingFoldMovesTheRowOffItsBandWhileThePageStaysOpen() {
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        openPage()
        val density = composeTestRule.density.density
        val placed = numberNode(TEST_AUTOMATIC_MB).getUnclippedBoundsInRoot()
        val middlePx = ((placed.top + placed.bottom) / 2f).value * density
        val foldTopPx = (middlePx - 12f).toInt()
        val foldBottomPx = (middlePx + 12f).toInt()
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, foldTopPx, 2000, foldBottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        val centreDp = (foldTopPx + foldBottomPx) / 2f / density
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / density) / 2f
        val topDp = floor(centreDp - halfDp)
        val bottomDp = ceil(centreDp + halfDp)
        val bounds = numberNode(TEST_AUTOMATIC_MB).getUnclippedBoundsInRoot()
        assertTrue(
            "the row at $bounds lies on the fold band $topDp..$bottomDp",
            bounds.bottom.value <= topDp + 0.5f || bounds.top.value >= bottomDp - 0.5f,
        )
        numberNode(TEST_AUTOMATIC_MB).assertExists()
    }

    @Test
    @Config(qualifiers = INNER_PANEL)
    fun anUprightFoldKeepsThePageClearOfTheCrease() {
        val widthPx = (851 * PIXELS_PER_DP).toInt()
        val centrePx = widthPx / 2
        val creasePx = 12
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(centrePx - creasePx / 2, 0, centrePx + creasePx / 2, 2100)
            override val isSeparating: Boolean = false
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        val reports = MutableStateFlow(WindowLayoutInfo(listOf(fold)))
        reportFolds(reports)
        openPage()
        val clearancePx = maxOf(CREASE_FLOOR_WIDTH_PX, creasePx.toFloat()) / 2f
        val leftmost = numberNode(TEST_AUTOMATIC_MB).fetchSemanticsNode().boundsInRoot.left
        assertTrue(
            "the page starts at $leftmost, inside the crease clearance ${centrePx + clearancePx}",
            leftmost >= centrePx + clearancePx - 1f,
        )
    }

    @Test
    fun theWholeControlStaysAboveTheKeyboardWhileTyping() {
        openPage()
        startTyping()
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        dispatchInsets(statusBarPx = 0, keyboardPx = (KEYBOARD_HEIGHT_DP * PIXELS_PER_DP).toInt())
        composeTestRule.waitForIdle()
        val root = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        val number = composeTestRule.onNodeWithTag("number-stop").getUnclippedBoundsInRoot()
        val minus = minusNode(8).getUnclippedBoundsInRoot()
        val plus = plusNode(32).getUnclippedBoundsInRoot()
        val top = root.bottom.value - KEYBOARD_HEIGHT_DP
        assertTrue("number cell bottom stays above keyboard top $top", number.bottom.value <= top + 0.5f)
        assertTrue("minus bottom ${minus.bottom} stays above keyboard top $top", minus.bottom.value <= top + 0.5f)
        assertTrue("plus bottom ${plus.bottom} stays above keyboard top $top", plus.bottom.value <= top + 0.5f)
        assertTrue("number cell stays inside the screen", sitsInside(number, root))
    }

    @Test
    @Config(qualifiers = INNER_PANEL)
    fun theWidePageFillsTheRightPaneAndAnotherRowAppliesTheOpenDraft() {
        openPage()
        rowNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Selected, true))
        backNode().assertDoesNotExist()
        val listRow = rowNode().fetchSemanticsNode().boundsInRoot
        val number = numberNode(TEST_AUTOMATIC_MB).fetchSemanticsNode().boundsInRoot
        assertTrue("the page stands right of the list row", number.left >= listRow.right)
        startTyping()
        replaceWholeDraft("25")
        fieldNode().assertTextEquals("25")
        // The list is scrolled to the Memory row, so the higher Track rows row is offscreen;
        // tap the visible Text size row.
        dumpTree("before press")
        composeTestRule.onNode(hasContentDescription("Text size") and hasClickAction()).performClick()
        composeTestRule.waitForIdle()
        dumpTree("after press")
        numberNode(25).assertDoesNotExist()
        numberNode(TEST_AUTOMATIC_MB).assertDoesNotExist()
        composeTestRule.onNode(hasContentDescription("Text size") and hasClickAction())
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.Selected, true))
        composeTestRule.onNode(hasContentDescription("Pane titles, 22 sp")).assertExists()
        assertEquals(
            "another row applied the open draft before leaving",
            TrackLevelMemoryLimit.Chosen(megabytes = 25),
            SessionStore.loadTrackLevelMemoryLimit(context, TEST_DEVICE_MEMORY_MB),
        )
    }

    @Test
    @Config(qualifiers = INNER_PANEL_DARK)
    fun thePageDrawsInTheDarkScheme() {
        openPage()
        numberNode(TEST_AUTOMATIC_MB).assertExists()
        plusNode(32).assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        resetNode().assertIsNotEnabled()
    }

}
