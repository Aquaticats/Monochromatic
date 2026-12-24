// Wiring cases of the Memory for track levels setting (D144), rendered for real under Robolectric: the Settings row
// and the stepper control in the one-pane and two-pane Settings, its typed number, keyboard and TalkBack semantics,
// its 48 dp targets, its stacked narrow layout, both themes and the largest font scale.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.View
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusManager
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.dp
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LocalTabletopBand
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LEVEL_MEMORY_FIELD_TAG
import dev.monochromatic.musicplayer.TRACK_LEVEL_MEMORY_MINUS_TAG
import dev.monochromatic.musicplayer.TRACK_LEVEL_MEMORY_NUMBER_TAG
import dev.monochromatic.musicplayer.TRACK_LEVEL_MEMORY_PLUS_TAG
import dev.monochromatic.musicplayer.TRACK_LEVEL_MEMORY_RESET_LABEL
import dev.monochromatic.musicplayer.TRACK_LEVEL_MEMORY_RESET_TAG
import dev.monochromatic.musicplayer.TRACK_LEVEL_MEMORY_ROW_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.TrackLevelMemoryLimitProcess
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.SETTINGS_ROW_TEXT_FOLLOWING_GAP
import dev.monochromatic.musicplayer.SETTINGS_TRACK_LEVEL_MEMORY_ICON
import dev.monochromatic.musicplayer.settingsPageContent
import dev.monochromatic.musicplayer.trackLevelMemoryRow
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_UNIT
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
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
import kotlin.math.abs

/** Qualifiers of the folded cover in light at three physical pixels per dp. */
private const val COVER_LIGHT = "w411dp-h891dp-xxhdpi"

/** Qualifiers of the folded cover in the system dark theme. */
private const val COVER_DARK = "w411dp-h891dp-night-xxhdpi"

/** Qualifiers of the unfolded inner panel, where Settings shows two panes. */
private const val INNER_PANEL = "w851dp-h700dp-xxhdpi"

/** Qualifiers of the unfolded inner panel in the system dark theme. */
private const val INNER_PANEL_DARK = "w851dp-h700dp-night-xxhdpi"

/** Qualifiers of a cover at one pixel per dp, so offset assertions are exact. */
private const val COVER_MDPI = "w411dp-h891dp-mdpi"

/** Qualifiers of a narrow cover at one pixel per dp, where the stepper stacks. */
private const val NARROW_MDPI = "w280dp-h800dp-mdpi"

/** Pixels per dp of the xxhdpi qualifiers. */
private const val PIXELS_PER_DP: Float = 3f

/** Smallest font scale Android offers, in the test's own terms. */
private const val ORDINARY_FONT_SCALE: Float = 1f

/** Largest font scale Android offers, used by the fit cases. */
private const val LARGEST_FONT_SCALE: Float = 2f

/** Device memory in whole megabytes used by the Settings cases. */
private const val TEST_DEVICE_MEMORY_MB: Int = 2048

/** Automatic size in MB for [TEST_DEVICE_MEMORY_MB]. */
private const val TEST_AUTOMATIC_MB: Int = 16

/** Idle sweep state the process holds while the host renders. */
private const val NO_SWEEP_DONE: Int = 0

/** Spoken label of the top bar's Settings button. */
private const val SETTINGS_BUTTON_LABEL: String = "Settings"

// What:     `private const val KEYBOARD_HEIGHT_DP: Int = 300` is the invented keyboard height of the keyboard case.
// Why:      It covers the lower part of the memory row on the outer screen, as the emulator's numeric keyboard did.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYBOARD_HEIGHT_DP = 300;
// ```
/** Height in dp of the invented software keyboard the keyboard cases open over the outer screen. */
private const val KEYBOARD_HEIGHT_DP: Int = 300

/** Email-style spoken text of one memory value. */
private fun spokenNumber(valueMb: Int): String =
    "$TRACK_LEVEL_MEMORY_SETTING_TITLE, $valueMb $TRACK_LEVEL_MEMORY_UNIT"

/** Spoken text of one step button's target. */
private fun stepDescription(larger: Boolean, targetMb: Int): String =
    (if (larger) "Larger" else "Smaller") + ", $targetMb $TRACK_LEVEL_MEMORY_UNIT"

/** Renders the memory row, the Settings page and the real host under Robolectric. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TrackLevelMemorySettingWiringTest {
    /** Compose rule hosting each case's content in a component activity, so Back can be pressed too. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<androidx.activity.ComponentActivity>()

    /** Engine that reports playing changes the way the real one does. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], with no native library or audio device involved. */
    private val controller = PlayerController(engine)

    /** Application context whose preference file holds the setting. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Input mode switch of the composition, to move from touch to keyboard input. */
    private lateinit var inputModes: InputModeManager

    /** Focus manager of the composition, for taking focus away from a field. */
    private lateinit var focusManager: FocusManager

    /** Colors the Settings page drew with, derived from the active theme. */
    private lateinit var scheme: androidx.compose.material3.ColorScheme

    /** Physical pixels per dp of the current test qualifiers. */
    private var pixelsPerDp: Float = PIXELS_PER_DP

    /** Root view of the composition, which receives the invented window insets. */
    private lateinit var composeView: View

    /** Width in dp of one ordinary word space in the number's body-large style, measured by the composition. */
    private var wordSpaceDp: Dp = 0.dp

    /** Limits the applier function was handed during the case, through its own test handoff. */
    private val applied: MutableList<TrackLevelMemoryLimit> = mutableListOf()

    /** Starts each case with no process runtime, no saved memory key, no applied limit and an idle sweep. */
    @Before
    fun resetState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        context.getSharedPreferences("session", Context.MODE_PRIVATE).edit()
            .remove("track_level_memory_limit")
            .commit()
        applied.clear()
        SweepProgress.reset()
        ShadowLog.clear()
    }

    /** Leaves no process runtime or saved memory key for the next case. */
    @After
    fun clearState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        context.getSharedPreferences("session", Context.MODE_PRIVATE).edit()
            .remove("track_level_memory_limit")
            .commit()
    }

    /** Log lines written by the applier function during the case. */
    private fun applyLogLines(): List<String> = ShadowLog.getLogs()
        .filter { line -> line.msg.startsWith("apply track level memory limit given=") }
        .map { line -> line.msg }

    /** Shows the real host with a fixed device memory, in the app theme, and waits for its first frames. */
    private fun showHost(fontScale: Float = ORDINARY_FONT_SCALE) {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            focusManager = LocalFocusManager.current
            composeView = LocalView.current
            CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, fontScale)) {
                playerTheme {
                    scheme = MaterialTheme.colorScheme
                    pixelsPerDp = LocalDensity.current.density
                    wordSpaceDp = measuredWordSpaceDp()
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

    /** Opens the Settings page from the top bar and scrolls the Memory row into view. */
    private fun openSettings() {
        composeTestRule.onNodeWithContentDescription(SETTINGS_BUTTON_LABEL).performClick()
        composeTestRule.waitForIdle()
        rowNode().performScrollTo()
        composeTestRule.waitForIdle()
    }

    /** Measures one ordinary word space in the number's body-large style, in dp, inside the composition. */
    @Composable
    private fun measuredWordSpaceDp(): Dp {
        /** Text measurer of the composition, using the same body-large style the number draws with. */
        val measurer = rememberTextMeasurer()
        return with(LocalDensity.current) {
            measurer.measure(text = AnnotatedString(" "), style = MaterialTheme.typography.bodyLarge).size.width.toDp()
        }
    }

    /** Shows the real one-pane Settings page over a caller-owned limit state and fixed device memory. */
    @Composable
    private fun settingsPageWithState(
        initial: TrackLevelMemoryLimit,
        fontScale: Float = ORDINARY_FONT_SCALE,
        onLimit: (TrackLevelMemoryLimit) -> Unit = { },
        tabletopBandState: MutableState<TabletopBand?>? = null,
    ) {
        /** Limit the page currently shows, written by each choice the control makes. */
        var limit: TrackLevelMemoryLimit by remember { mutableStateOf(initial) }
        /** Template lines the Settings rows need, one invented line per kind. */
        val lines: Map<TemplateKind, String> = TemplateKind.entries.associateWith { kind -> "line of ${kind.name}" }
        CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, fontScale)) {
            playerTheme {
                scheme = MaterialTheme.colorScheme
                pixelsPerDp = LocalDensity.current.density
                composeView = LocalView.current
                wordSpaceDp = measuredWordSpaceDp()
                inputModes = LocalInputModeManager.current
                focusManager = LocalFocusManager.current
                CompositionLocalProvider(LocalTabletopBand provides tabletopBandState?.value) {
                    Box(modifier = Modifier.fillMaxSize()) {
                        settingsPageContent(
                            templateLines = lines,
                            autoPlayOnSelect = true,
                            onToggleAutoPlay = { },
                            onBack = { },
                            onOpenTemplate = { },
                            onOpenLicenses = { },
                            onOpenPermissions = { },
                            trackLevelMemoryLimit = limit,
                            deviceMemoryMb = TEST_DEVICE_MEMORY_MB,
                            onChooseTrackLevelMemoryLimit = { next ->
                                limit = next
                                onLimit(next)
                            },
                            onTrackLevelMemoryEdit = { },
                            modifier = Modifier.fillMaxSize(),
                        )
                    }
                }
            }
        }
    }

    /** Shows the real Settings page over a caller-owned limit state and waits for its frames. */
    private fun showSettingsPage(
        initial: TrackLevelMemoryLimit = TrackLevelMemoryLimit.Automatic,
        fontScale: Float = ORDINARY_FONT_SCALE,
        onLimit: (TrackLevelMemoryLimit) -> Unit = { },
        tabletopBandState: MutableState<TabletopBand?>? = null,
    ) {
        composeTestRule.setContent {
            settingsPageWithState(
                initial = initial,
                fontScale = fontScale,
                onLimit = onLimit,
                tabletopBandState = tabletopBandState,
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Shows only the memory row in the app theme over the real Settings icon circle, in a bounded box. */
    @Composable
    private fun rowOnly(
        initial: TrackLevelMemoryLimit,
        fontScale: Float,
        onLimit: (TrackLevelMemoryLimit) -> Unit,
    ) {
        /** Limit the row currently shows, written by each choice the control makes. */
        var limit: TrackLevelMemoryLimit by remember { mutableStateOf(initial) }
        CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, fontScale)) {
            playerTheme {
                Box(modifier = Modifier.fillMaxSize()) {
                    trackLevelMemoryRow(
                        icon = SETTINGS_TRACK_LEVEL_MEMORY_ICON,
                        limit = limit,
                        deviceMemoryMb = TEST_DEVICE_MEMORY_MB,
                        textEndExtra = 0.dp,
                        onChoose = { next ->
                            limit = next
                            onLimit(next)
                        },
                        onEditingChanged = { },
                    )
                }
            }
        }
    }

    /** Shows only the memory row and waits for its frames. */
    private fun showRowOnly(
        initial: TrackLevelMemoryLimit = TrackLevelMemoryLimit.Automatic,
        fontScale: Float = ORDINARY_FONT_SCALE,
        onLimit: (TrackLevelMemoryLimit) -> Unit = { },
    ) {
        composeTestRule.setContent { rowOnly(initial = initial, fontScale = fontScale, onLimit = onLimit) }
        composeTestRule.waitForIdle()
    }

    /** Switches the composition to keyboard input, where focus and the ring show. */
    private fun useKeyboard() {
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
    }

    /** The number target at rest. */
    private fun numberNode() = composeTestRule.onNodeWithTag(TRACK_LEVEL_MEMORY_NUMBER_TAG)

    /** The editable digit field while typing. */
    private fun fieldNode() = composeTestRule.onNodeWithTag(TRACK_LEVEL_MEMORY_FIELD_TAG)

    /** The smaller step button. */
    private fun minusNode() = composeTestRule.onNodeWithTag(TRACK_LEVEL_MEMORY_MINUS_TAG)

    /** The larger step button. */
    private fun plusNode() = composeTestRule.onNodeWithTag(TRACK_LEVEL_MEMORY_PLUS_TAG)

    /** The reset button. */
    private fun resetNode() = composeTestRule.onNodeWithTag(TRACK_LEVEL_MEMORY_RESET_TAG)

    /** The whole row. */
    private fun rowNode() = composeTestRule.onNodeWithTag(TRACK_LEVEL_MEMORY_ROW_TAG)

    /** Taps the number and waits for the editing field. */
    private fun startTypingByTap() {
        numberNode().performClick()
        composeTestRule.waitForIdle()
    }

    /** Replaces the draft with [text], as typing or a paste does, and waits for the frame. */
    private fun replaceDraft(text: String) {
        fieldNode().performTextInput(text)
        composeTestRule.waitForIdle()
    }

    /** Replaces the whole draft with [text], as selecting and pasting does, and waits for the frame. */
    private fun replaceWholeDraft(text: String) {
        fieldNode().performTextReplacement(text)
        composeTestRule.waitForIdle()
    }

    /** Dispatches invented window insets (a status bar and a keyboard) to the composition and waits for the frames. */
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

    /** Asserts [expected] and [actual] are within [tolerance] dp of each other. */
    private fun assertDpClose(
        message: String,
        expected: Dp,
        actual: Dp,
        tolerance: Dp = 0.5.dp,
    ) {
        assertTrue("$message: expected $expected but was $actual", abs(expected.value - actual.value) <= tolerance.value)
    }

    /** Vertical centre of [bounds] in dp. */
    private fun centreY(bounds: DpRect): Float = (bounds.top.value + bounds.bottom.value) / 2f

    /** Bounds of the first text node whose exact text is [text]. */
    private fun textBounds(text: String): DpRect =
        composeTestRule.onNodeWithText(text, useUnmergedTree = true).getUnclippedBoundsInRoot()

    /** Bounds of the row's title text. */
    private fun titleBounds(): DpRect = textBounds(TRACK_LEVEL_MEMORY_SETTING_TITLE)

    /** Asserts the value and its MB unit are centred together with one ordinary word space inside the number cell. */
    private fun assertNumberUnitPairCentred(editing: Boolean, valueText: String) {
        /** Bounds of the number cell, border included. */
        val cell: DpRect = numberNode().getUnclippedBoundsInRoot()
        /** Bounds of the number text at rest or of the editing field while typing. */
        val value: DpRect = if (editing) {
            fieldNode().getUnclippedBoundsInRoot()
        } else {
            textBounds(valueText)
        }
        /** Bounds of the MB unit text. */
        val unit: DpRect = textBounds(TRACK_LEVEL_MEMORY_UNIT)
        assertTrue("value stays inside the cell: $value vs $cell", value.left >= cell.left - 0.5.dp)
        assertTrue("unit stays inside the cell: $unit vs $cell", unit.right <= cell.right + 0.5.dp)
        assertTrue("value ends before the unit: $value vs $unit", value.right <= unit.left + 0.5.dp)
        /** Measured gap in dp between the value's right edge and the unit's left edge. */
        val gap: Dp = unit.left - value.right
        assertDpClose("ordinary word space between value and unit", wordSpaceDp, gap, tolerance = 0.2.dp)
        /** Horizontal centre of the pair, in dp. */
        val pairCentre: Float = (value.left.value + unit.right.value) / 2f
        /** Horizontal centre of the number cell, in dp. */
        val cellCentre: Float = (cell.left.value + cell.right.value) / 2f
        assertTrue(
            "number and unit are centred together in the cell: pair centre $pairCentre vs cell centre $cellCentre",
            abs(pairCentre - cellCentre) <= 1f,
        )
        /** Space between the value's left edge and the cell's left inner edge, in dp. */
        val leftInset: Float = value.left.value - cell.left.value
        /** Space between the unit's right edge and the cell's right inner edge, in dp. */
        val rightInset: Float = cell.right.value - unit.right.value
        assertTrue(
            "number and unit have even space on both sides: left $leftInset vs right $rightInset",
            abs(leftInset - rightInset) <= 1f,
        )
    }

    /** Asserts minus, number and plus stand in one line and the control starts at the title's text. */
    private fun assertOneLineAtTitleStart() {
        /** Bounds of the row's title text. */
        val title: DpRect = titleBounds()
        /** Bounds of the minus step button. */
        val minus: DpRect = minusNode().getUnclippedBoundsInRoot()
        /** Bounds of the number cell. */
        val number: DpRect = numberNode().getUnclippedBoundsInRoot()
        /** Bounds of the plus step button. */
        val plus: DpRect = plusNode().getUnclippedBoundsInRoot()
        assertDpClose("minus begins where the title's text begins", title.left, minus.left)
        assertTrue("minus stands left of the number: $minus vs $number", minus.right <= number.left + 0.5.dp)
        assertTrue("number stands left of the plus: $number vs $plus", number.right <= plus.left + 0.5.dp)
        assertFalse("minus and number do not overlap", overlaps(minus, number))
        assertFalse("plus and number do not overlap", overlaps(plus, number))
        assertTrue(
            "minus and number share one line: centres ${centreY(minus)} and ${centreY(number)}",
            abs(centreY(minus) - centreY(number)) <= 1f,
        )
        assertTrue(
            "plus and number share one line: centres ${centreY(plus)} and ${centreY(number)}",
            abs(centreY(plus) - centreY(number)) <= 1f,
        )
    }

    /** Asserts the two-line control begins at the title's text, with the buttons under the number. */
    private fun assertStackedAtTitleStart() {
        /** Bounds of the row's title text. */
        val title: DpRect = titleBounds()
        /** Bounds of the minus step button. */
        val minus: DpRect = minusNode().getUnclippedBoundsInRoot()
        /** Bounds of the number cell. */
        val number: DpRect = numberNode().getUnclippedBoundsInRoot()
        /** Bounds of the plus step button. */
        val plus: DpRect = plusNode().getUnclippedBoundsInRoot()
        assertDpClose("the number begins where the title's text begins", title.left, number.left)
        assertDpClose("the minus button begins where the title's text begins", title.left, minus.left)
        assertTrue("minus sits under the number: $minus vs $number", minus.top >= number.bottom - 0.5.dp)
        assertTrue("plus sits under the number: $plus vs $number", plus.top >= number.bottom - 0.5.dp)
        assertFalse("minus and number do not overlap", overlaps(minus, number))
        assertFalse("plus and number do not overlap", overlaps(plus, number))
        assertFalse("the two buttons do not overlap", overlaps(minus, plus))
        assertTrue(
            "minus and plus share the button row: centres ${centreY(minus)} and ${centreY(plus)}",
            abs(centreY(minus) - centreY(plus)) <= 1f,
        )
    }

    /** Asserts the reset label starts at the title's text and the reset target stays at least 48 dp high. */
    private fun assertResetAtTitleStartAndTallEnough() {
        /** Bounds of the row's title text. */
        val title: DpRect = titleBounds()
        /** Bounds of the reset button's visible label. */
        val label: DpRect = textBounds(TRACK_LEVEL_MEMORY_RESET_LABEL)
        /** Bounds of the reset button's target. */
        val target: DpRect = resetNode().getUnclippedBoundsInRoot()
        assertDpClose("reset text begins where the title's text begins", title.left, label.left)
        assertTrue("reset target is at least 48 dp high: $target", target.bottom.value - target.top.value >= 48f)
        assertTrue("reset target is at least 48 dp wide: $target", target.right.value - target.left.value >= 48f)
    }

    /** Asserts the supporting line and the control have the page's row-text-to-following distance between them. */
    private fun assertSupportingLineToControlGap(supportingText: String) {
        /** Bounds of the supporting line. */
        val supporting: DpRect = textBounds(supportingText)
        /** Top edge in dp of the whole minus-number-plus control. */
        val controlTop: Float = minOf(
            minusNode().getUnclippedBoundsInRoot().top.value,
            numberNode().getUnclippedBoundsInRoot().top.value,
            plusNode().getUnclippedBoundsInRoot().top.value,
        )
        /** Measured gap in dp between the supporting line and the control. */
        val gap: Float = controlTop - supporting.bottom.value
        assertTrue(
            "supporting line to control gap is ${SETTINGS_ROW_TEXT_FOLLOWING_GAP}: was $gap dp",
            abs(gap - SETTINGS_ROW_TEXT_FOLLOWING_GAP.value) <= 1f,
        )
    }

    /** Whether [inner] lies inside [outer] with no edge outside it. */
    private fun sitsInside(inner: DpRect, outer: DpRect): Boolean =
        inner.left >= outer.left && inner.top >= outer.top && inner.right <= outer.right && inner.bottom <= outer.bottom

    /** Whether two boxes overlap with a positive area. */
    private fun overlaps(a: DpRect, b: DpRect): Boolean =
        a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top

    /** Asserts the text named [text] reaches its last character with no ellipsis on any line. */
    private fun assertTextNotCut(text: String) {
        val node = composeTestRule.onNodeWithText(text, useUnmergedTree = true).fetchSemanticsNode()
        val read = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
        checkNotNull(read) { "no layout result for $text" }
        val results = mutableListOf<TextLayoutResult>()
        check(read(results)) { "the layout action did not answer for $text" }
        val layout = results.single()
        for (line in 0 until layout.lineCount) {
            assertFalse("line $line of $text ends in an ellipsis", layout.isLineEllipsized(line))
        }
        assertEquals(
            "the last line of $text reaches its last character",
            text.length,
            layout.getLineEnd(layout.lineCount - 1, visibleEnd = false),
        )
    }

    //region The row and the settings page

    /** A fresh install shows the Memory group, its row, Automatic's size and an inactive reset. */
    @Test(timeout = CASE_LIMIT_MS)
    fun automaticShowsItsSizeOnThisDeviceAndAnInactiveReset() {
        showSettingsPage()
        composeTestRule.onNodeWithText("Memory").assertExists()
            .assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE).assertExists()
        composeTestRule.onNodeWithText("Automatic, up to $TEST_AUTOMATIC_MB MB on this device").assertExists()
        numberNode().assertTextEquals(TEST_AUTOMATIC_MB.toString(), TRACK_LEVEL_MEMORY_UNIT)
        resetNode().assertIsNotEnabled()
        composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_RESET_LABEL).assertExists()
    }

    /** A tap on plus while Automatic holds chooses the next power of two and shows the chosen supporting line. */
    @Test(timeout = CASE_LIMIT_MS)
    fun tappingPlusWhileAutomaticHoldsChoosesTheNextPowerOfTwo() {
        showSettingsPage()
        plusNode().performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Up to 32 MB").assertExists()
        numberNode().assertTextEquals("32", TRACK_LEVEL_MEMORY_UNIT)
        resetNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        composeTestRule.onNodeWithTag(TRACK_LEVEL_MEMORY_RESET_TAG).assert(SemanticsMatcher("enabled") { node ->
            node.config.getOrNull(SemanticsProperties.Disabled) == null
        })
    }

    /** Minus and plus step through powers of two and save each choice through the host's applier. */
    @Test(timeout = CASE_LIMIT_MS)
    fun minusAndPlusStepThroughPowersOfTwoAndApplyEachChangeThroughTheHost() {
        showHost()
        openSettings()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
        plusNode().performClick()
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("32", TRACK_LEVEL_MEMORY_UNIT)
        assertEquals(
            listOf(
                "apply track level memory limit given=automatic",
                "apply track level memory limit given=32 MB",
            ),
            applyLogLines(),
        )
        minusNode().performClick()
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("16", TRACK_LEVEL_MEMORY_UNIT)
        assertEquals("apply track level memory limit given=16 MB", applyLogLines().last())
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 16),
            SessionStore.loadTrackLevelMemoryLimit(context, TEST_DEVICE_MEMORY_MB),
        )
        resetNode().performClick()
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals(TEST_AUTOMATIC_MB.toString(), TRACK_LEVEL_MEMORY_UNIT)
        assertEquals("apply track level memory limit given=automatic", applyLogLines().last())
        assertEquals(TrackLevelMemoryLimit.Automatic, SessionStore.loadTrackLevelMemoryLimit(context, TEST_DEVICE_MEMORY_MB))
    }

    /** A saved chosen size is applied once when the host starts and is shown when Settings opens. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSavedChosenSizeIsAppliedOnceAtStartAndShownWhenSettingsOpens() {
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = 64))
        showHost()
        assertEquals(listOf("apply track level memory limit given=64 MB"), applyLogLines())
        openSettings()
        numberNode().assertTextEquals("64", TRACK_LEVEL_MEMORY_UNIT)
        composeTestRule.onNodeWithText("Up to 64 MB").assertExists()
        assertEquals("recomposition applies nothing else", listOf("apply track level memory limit given=64 MB"), applyLogLines())
    }

    /** Typing the same number, or an empty field, or toggling another setting applies nothing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anUnchangedTypedValueAndUnrelatedChangesApplyNothingElse() {
        showHost()
        openSettings()
        startTypingByTap()
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        startTypingByTap()
        fieldNode().performTextInputSelection(TextRange(0, 2))
        fieldNode().performKeyInput { pressKey(Key.Backspace) }
        composeTestRule.waitForIdle()
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals(TEST_AUTOMATIC_MB.toString(), TRACK_LEVEL_MEMORY_UNIT)
        composeTestRule.onNode(hasClickAction() and hasText("Playing track", substring = true))
            .performScrollTo().performClick()
        composeTestRule.waitForIdle()
        assertEquals(listOf("apply track level memory limit given=automatic"), applyLogLines())
    }

    /** A tap selects the old number, and the first typed digit replaces it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapSelectsTheOldNumberAndTheFirstDigitReplacesIt() {
        showSettingsPage()
        startTypingByTap()
        fieldNode().assertIsFocused()
        val field = fieldNode().fetchSemanticsNode()
        assertEquals(
            TextRange(0, TEST_AUTOMATIC_MB.toString().length),
            field.config.getOrNull(SemanticsProperties.TextSelectionRange),
        )
        replaceDraft("8")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("8", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** Done applies the typed number, and a value outside the range becomes the nearest allowed one. */
    @Test(timeout = CASE_LIMIT_MS)
    fun doneAppliesTheTypedNumberAndClampsIt() {
        showSettingsPage()
        startTypingByTap()
        replaceDraft("2")
        replaceDraft("0")
        replaceDraft("4")
        replaceDraft("8")
        replaceDraft("0")
        replaceDraft("0")
        fieldNode().performImeAction()
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("2048", TRACK_LEVEL_MEMORY_UNIT)
        composeTestRule.onNodeWithText("Up to 2048 MB").assertExists()
        startTypingByTap()
        replaceDraft("0")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("1", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** Enter applies the typed number and leaves the field, returning focus to the number target. */
    @Test(timeout = CASE_LIMIT_MS)
    fun enterAppliesTheTypedNumberAndReturnsFocusToTheNumber() {
        showSettingsPage()
        useKeyboard()
        numberNode().requestFocus()
        numberNode().assertIsFocused()
        numberNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        replaceDraft("4")
        replaceDraft("0")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode().assertIsFocused()
        numberNode().assertTextEquals("40", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** Leaving the field applies its draft. */
    @Test(timeout = CASE_LIMIT_MS)
    fun leavingTheFieldAppliesTheDraft() {
        showSettingsPage()
        startTypingByTap()
        replaceDraft("6")
        replaceDraft("4")
        composeTestRule.runOnIdle { checkNotNull(focusManager).clearFocus() }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("64", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** Escape puts the old number back without applying anything. */
    @Test(timeout = CASE_LIMIT_MS)
    fun escapePutsTheOldNumberBack() {
        /** Limits the control produced during the case. */
        val chosen = mutableListOf<TrackLevelMemoryLimit>()
        showSettingsPage(onLimit = { next -> chosen += next })
        startTypingByTap()
        replaceDraft("5")
        replaceDraft("0")
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals(TEST_AUTOMATIC_MB.toString(), TRACK_LEVEL_MEMORY_UNIT)
        composeTestRule.onNodeWithText("Automatic, up to $TEST_AUTOMATIC_MB MB on this device").assertExists()
        assertEquals(emptyList<TrackLevelMemoryLimit>(), chosen)
    }

    /** System Back while typing puts the old number back instead of leaving Settings. */
    @Test(timeout = CASE_LIMIT_MS)
    fun backWhileTypingPutsTheOldNumberBackAndStaysOnSettings() {
        showHost()
        openSettings()
        startTypingByTap()
        replaceDraft("5")
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals(TEST_AUTOMATIC_MB.toString(), TRACK_LEVEL_MEMORY_UNIT)
        composeTestRule.onNodeWithText("Templates").assertExists()
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SETTINGS_BUTTON_LABEL).assertExists()
    }

    /** Letters and signs are refused by the field, which keeps the last accepted digits. */
    @Test(timeout = CASE_LIMIT_MS)
    fun onlyDigitsGetIntoTheField() {
        showSettingsPage()
        startTypingByTap()
        replaceDraft("1")
        fieldNode().performTextInput("a-.")
        composeTestRule.waitForIdle()
        fieldNode().assertTextEquals("1")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("1", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** TalkBack reads the number with its name, value and unit, and each button with its action and target. */
    @Test(timeout = CASE_LIMIT_MS)
    fun talkBackReadsTheNumberValueUnitAndEachButtonWithItsActionAndTarget() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        numberNode().assert(
            SemanticsMatcher.expectValue(SemanticsProperties.ContentDescription, listOf(spokenNumber(64))),
        )
        minusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf(stepDescription(larger = false, targetMb = 32)),
            ),
        )
        plusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf(stepDescription(larger = true, targetMb = 128)),
            ),
        )
        minusNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        plusNode().assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
    }

    /** At the smallest size the minus button is disabled and says the boundary it stopped at. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMinusButtonIsDisabledAndSpeaksItsBoundaryAtTheSmallestSize() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 1))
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
                listOf(stepDescription(larger = true, targetMb = 2)),
            ),
        )
    }

    /** At the device's memory the plus button is disabled and says the boundary it stopped at. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlusButtonIsDisabledAndSpeaksItsBoundaryAtTheLargestSize() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = TEST_DEVICE_MEMORY_MB))
        plusNode().assertIsNotEnabled()
        plusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf("Larger, at the largest size of $TEST_DEVICE_MEMORY_MB MB"),
            ),
        )
        minusNode().assert(
            SemanticsMatcher.expectValue(
                SemanticsProperties.ContentDescription,
                listOf(stepDescription(larger = false, targetMb = 1024)),
            ),
        )
    }

    /** Every target, the number included, is at least 48 by 48 dp. */
    @Test(timeout = CASE_LIMIT_MS)
    fun everyTargetIsAtLeastFortyEightByFortyEightDp() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        minusNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        numberNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        plusNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        resetNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
    }

    /** At rest the number cell has an outline of the outline role around its box. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_MDPI)
    fun theNumberShowsAnOutlineAtRest() {
        showSettingsPage()
        composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE).assertExists()
        val bounds = numberNode().getUnclippedBoundsInRoot()
        val expected = scheme.outline.toArgb()
        val image = composeTestRule.onRoot().captureToImage()
        // On the top border just inside the rounded corner's straight run, the outline role is drawn.
        val x = ((bounds.left.value + bounds.right.value) / 2f * pixelsPerDp).toInt()
        val y = (bounds.top.value * pixelsPerDp).toInt()
        val pixel = image.toPixelMap()[x, y].toArgb()
        assertTrue("outline at rest was $pixel, expected $expected", pixel == expected)
    }

    /** The keyboard reaches minus, the number, plus and the reset in order, and Space activates a focused button. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theKeyboardReachesEveryControlAndActivatesIt() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        useKeyboard()
        minusNode().requestFocus()
        minusNode().assertIsFocused()
        minusNode().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        numberNode().assertIsFocused()
        numberNode().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        plusNode().assertIsFocused()
        plusNode().performKeyInput { pressKey(Key.Spacebar) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("128", TRACK_LEVEL_MEMORY_UNIT)
        plusNode().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        resetNode().assertIsFocused()
        resetNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals(TEST_AUTOMATIC_MB.toString(), TRACK_LEVEL_MEMORY_UNIT)
    }

    /** A digit typed on the focused number at rest starts editing with that digit in place of the old number. */
    @Test(timeout = CASE_LIMIT_MS)
    fun typingADigitOnTheFocusedNumberStartsEditingWithIt() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        useKeyboard()
        numberNode().requestFocus()
        numberNode().performKeyInput { pressKey(Key.Eight) }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        fieldNode().assertTextEquals("8")
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("8", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** Left and Right on the focused number at rest step to the smaller and larger power of two. */
    @Test(timeout = CASE_LIMIT_MS)
    fun leftAndRightOnTheFocusedNumberStepIt() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        useKeyboard()
        numberNode().requestFocus()
        numberNode().performKeyInput { pressKey(Key.DirectionLeft) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("32", TRACK_LEVEL_MEMORY_UNIT)
        numberNode().performKeyInput { pressKey(Key.DirectionRight) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("64", TRACK_LEVEL_MEMORY_UNIT)
        numberNode().performKeyInput { pressKey(Key.DirectionRight) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("128", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** No player shortcut or Escape's Settings close fires while the number is being typed. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun playerShortcutsAndEscapeDoNotFireWhileTyping() {
        showHost()
        openSettings()
        composeTestRule.onNodeWithText("Templates").assertExists()
        useKeyboard()
        numberNode().requestFocus()
        numberNode().performKeyInput { pressKey(Key.Enter) }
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
        assertFalse("Space in the field did not toggle playback", engine.playing)
        assertTrue("nothing was loaded", engine.loads.isEmpty())
        fieldNode().performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals(TEST_AUTOMATIC_MB.toString(), TRACK_LEVEL_MEMORY_UNIT)
    }

    /** A button press while typing steps from the draft number rather than the old value. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aButtonPressWhileTypingStepsFromTheDraft() {
        showSettingsPage()
        startTypingByTap()
        replaceDraft("6")
        replaceDraft("4")
        plusNode().performClick()
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("128", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** The two-pane Settings keeps the memory row in the list pane and selecting a template still works. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theTwoPaneSettingsHoldsTheMemoryRowAndItsControls() {
        showHost()
        openSettings()
        composeTestRule.onNode(hasText("Track rows") and hasClickAction()).assertIsSelected()
        composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE).assertExists()
        minusNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        numberNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        plusNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        plusNode().performClick()
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("32", TRACK_LEVEL_MEMORY_UNIT)
        composeTestRule.onNode(hasText("Track rows") and hasClickAction()).assertIsSelected()
        composeTestRule.onNode(hasText("Playing track", substring = true) and hasClickAction())
            .performScrollTo().performClick()
        composeTestRule.waitForIdle()
        numberNode().assertTextEquals("32", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** Both themes draw the row, its number and its outline without relying on color alone. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun theRowWorksInTheDarkScheme() {
        showSettingsPage()
        composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE).assertExists()
        numberNode().assertTextEquals(TEST_AUTOMATIC_MB.toString(), TRACK_LEVEL_MEMORY_UNIT)
        plusNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        val bounds = numberNode().getUnclippedBoundsInRoot()
        val image = composeTestRule.onRoot().captureToImage()
        val x = ((bounds.left.value + bounds.right.value) / 2f * pixelsPerDp).toInt()
        val y = (bounds.top.value * pixelsPerDp).toInt()
        assertEquals(scheme.outline.toArgb(), image.toPixelMap()[x, y].toArgb())
        assertEquals(0xFF000000.toInt(), image.toPixelMap()[4, y].toArgb())
    }

    /** The narrow list pane stacks the buttons under the number without cutting its digits or overlapping. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = NARROW_MDPI)
    fun theNarrowPaneStacksTheButtonsUnderTheNumberWithoutCuttingIt() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 2048))
        val number = numberNode().getUnclippedBoundsInRoot()
        val minus = minusNode().getUnclippedBoundsInRoot()
        val plus = plusNode().getUnclippedBoundsInRoot()
        val row = rowNode().getUnclippedBoundsInRoot()
        assertTrue("minus under the number: $minus vs $number", minus.top >= number.bottom)
        assertTrue("plus under the number: $plus vs $number", plus.top >= number.bottom)
        assertFalse("minus and number do not overlap", overlaps(minus, number))
        assertFalse("plus and number do not overlap", overlaps(plus, number))
        assertFalse("the two buttons do not overlap", overlaps(minus, plus))
        assertTrue("the number stays inside the row: $number vs $row", sitsInside(number, row))
        assertTrue("minus stays inside the row", sitsInside(minus, row))
        assertTrue("plus stays inside the row", sitsInside(plus, row))
        numberNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        numberNode().assertTextEquals("2048", TRACK_LEVEL_MEMORY_UNIT)
    }

    /** At the largest font size the widest number still fits the cell and its buttons keep 48 dp targets. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLargestFontFitsTheWidestNumberAndKeepsItsTargets() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = TEST_DEVICE_MEMORY_MB), fontScale = LARGEST_FONT_SCALE)
        val number = numberNode().getUnclippedBoundsInRoot()
        val minus = minusNode().getUnclippedBoundsInRoot()
        val plus = plusNode().getUnclippedBoundsInRoot()
        val reset = resetNode().getUnclippedBoundsInRoot()
        val row = rowNode().getUnclippedBoundsInRoot()
        assertFalse("minus does not overlap the number", overlaps(minus, number))
        assertFalse("plus does not overlap the number", overlaps(plus, number))
        assertFalse("reset does not overlap the number", overlaps(reset, number))
        assertTrue("number inside the row", sitsInside(number, row))
        assertTrue("minus inside the row", sitsInside(minus, row))
        assertTrue("plus inside the row", sitsInside(plus, row))
        assertTrue("reset inside the row", sitsInside(reset, row))
        numberNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        minusNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        plusNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        assertTrue(
            "title inside the row at the largest font",
            sitsInside(
                composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE, useUnmergedTree = true)
                    .getUnclippedBoundsInRoot(),
                row,
            ),
        )
        assertTrue(
            "supporting line inside the row at the largest font",
            sitsInside(
                composeTestRule.onNodeWithText("Up to $TEST_DEVICE_MEMORY_MB MB", useUnmergedTree = true)
                    .getUnclippedBoundsInRoot(),
                row,
            ),
        )
        assertTextNotCut(TRACK_LEVEL_MEMORY_SETTING_TITLE)
        assertTextNotCut("Up to $TEST_DEVICE_MEMORY_MB MB")
        assertTextNotCut(TRACK_LEVEL_MEMORY_RESET_LABEL)
        assertOneLineAtTitleStart()
        assertNumberUnitPairCentred(editing = false, valueText = TEST_DEVICE_MEMORY_MB.toString())
        assertResetAtTitleStartAndTallEnough()
        assertSupportingLineToControlGap("Up to $TEST_DEVICE_MEMORY_MB MB")
        // The cell shows value and unit as two texts that must not overflow the cell's width.
        val unitNode = composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_UNIT, useUnmergedTree = true)
        val unitBounds = unitNode.getUnclippedBoundsInRoot()
        assertTrue("unit ends inside the cell: $unitBounds vs $number", unitBounds.right <= number.right + 0.5.dp)
        assertTrue("unit starts inside the cell", unitBounds.left >= number.left - 0.5.dp)
        val valueNode = composeTestRule.onNodeWithText(TEST_DEVICE_MEMORY_MB.toString(), useUnmergedTree = true)
        val valueBounds = valueNode.getUnclippedBoundsInRoot()
        assertTrue("value starts inside the cell: $valueBounds vs $number", valueBounds.left >= number.left - 0.5.dp)
        assertTrue("value ends before the unit: $valueBounds vs $unitBounds", valueBounds.right <= unitBounds.left + 0.5.dp)
    }

    /** In the narrow two-pane list pane at the largest font the stacked control stays inside the row. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theTwoPaneListPaneAtTheLargestFontFitsWithoutOverlap() {
        showHost(fontScale = LARGEST_FONT_SCALE)
        openSettings()
        val row = rowNode().getUnclippedBoundsInRoot()
        val number = numberNode().getUnclippedBoundsInRoot()
        val minus = minusNode().getUnclippedBoundsInRoot()
        val plus = plusNode().getUnclippedBoundsInRoot()
        val reset = resetNode().getUnclippedBoundsInRoot()
        assertFalse("minus does not overlap the number", overlaps(minus, number))
        assertFalse("plus does not overlap the number", overlaps(plus, number))
        assertFalse("reset does not overlap the control", overlaps(reset, number))
        assertTrue("number inside the row", sitsInside(number, row))
        assertTrue("minus inside the row", sitsInside(minus, row))
        assertTrue("plus inside the row", sitsInside(plus, row))
        numberNode().assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        assertTrue(
            "title inside the row in the narrow pane at the largest font",
            sitsInside(
                composeTestRule.onNodeWithText(TRACK_LEVEL_MEMORY_SETTING_TITLE, useUnmergedTree = true)
                    .getUnclippedBoundsInRoot(),
                row,
            ),
        )
        assertTrue(
            "supporting line inside the row in the narrow pane at the largest font",
            sitsInside(
                composeTestRule.onNodeWithText("Automatic, up to $TEST_AUTOMATIC_MB MB on this device", useUnmergedTree = true)
                    .getUnclippedBoundsInRoot(),
                row,
            ),
        )
        assertTextNotCut(TRACK_LEVEL_MEMORY_SETTING_TITLE)
        assertTextNotCut("Automatic, up to $TEST_AUTOMATIC_MB MB on this device")
    }

    //region The four layout faults

    /** The number and MB are centred together with an ordinary word space at rest, from one digit to the widest. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNumberAndUnitAreCentredTogetherWithAnOrdinaryWordSpaceAtRest() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 1))
        assertNumberUnitPairCentred(editing = false, valueText = "1")
        startTypingByTap()
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertNumberUnitPairCentred(editing = false, valueText = "1")
        startTypingByTap()
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertNumberUnitPairCentred(editing = false, valueText = TEST_DEVICE_MEMORY_MB.toString())
    }

    /** The number and MB are centred together with an ordinary word space while typing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNumberAndUnitAreCentredTogetherWithAnOrdinaryWordSpaceWhileTyping() {
        showSettingsPage()
        startTypingByTap()
        replaceWholeDraft("1")
        assertNumberUnitPairCentred(editing = true, valueText = "1")
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        assertNumberUnitPairCentred(editing = true, valueText = TEST_DEVICE_MEMORY_MB.toString())
    }

    /** The pair stays centred with a word space at the largest font in the dark scheme. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun theNumberAndUnitStayCentredAtTheLargestFontInDark() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = TEST_DEVICE_MEMORY_MB), fontScale = LARGEST_FONT_SCALE)
        assertNumberUnitPairCentred(editing = false, valueText = TEST_DEVICE_MEMORY_MB.toString())
        rowNode().performScrollTo()
        composeTestRule.waitForIdle()
        startTypingByTap()
        replaceWholeDraft("1")
        assertNumberUnitPairCentred(editing = true, valueText = "1")
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        assertNumberUnitPairCentred(editing = true, valueText = TEST_DEVICE_MEMORY_MB.toString())
    }

    /** In the two-pane list pane the control is one line starting at the title's text when it fits. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theTwoPaneListPaneKeepsTheControlInOneLineAtTheTitleStart() {
        showHost(fontScale = ORDINARY_FONT_SCALE)
        openSettings()
        startTypingByTap()
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertOneLineAtTitleStart()
        assertNumberUnitPairCentred(editing = false, valueText = TEST_DEVICE_MEMORY_MB.toString())
        assertSupportingLineToControlGap("Up to $TEST_DEVICE_MEMORY_MB MB")
        assertTextNotCut(TEST_DEVICE_MEMORY_MB.toString())
    }

    /** In the two-pane list pane in the dark scheme the one-line control starts at the title's text. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL_DARK)
    fun theTwoPaneListPaneKeepsTheControlInOneLineAtTheTitleStartInDark() {
        showHost(fontScale = ORDINARY_FONT_SCALE)
        openSettings()
        startTypingByTap()
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertOneLineAtTitleStart()
        assertNumberUnitPairCentred(editing = false, valueText = TEST_DEVICE_MEMORY_MB.toString())
        assertSupportingLineToControlGap("Up to $TEST_DEVICE_MEMORY_MB MB")
    }

    /** In the narrow list pane at the largest font the two-line control starts at the title's text. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theTwoPaneListPaneStacksTheControlAtTheTitleStart() {
        showHost(fontScale = LARGEST_FONT_SCALE)
        openSettings()
        startTypingByTap()
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        fieldNode().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertStackedAtTitleStart()
        assertNumberUnitPairCentred(editing = false, valueText = TEST_DEVICE_MEMORY_MB.toString())
        assertTextNotCut(TEST_DEVICE_MEMORY_MB.toString())
    }

    /** On the outer screen the reset label starts at the title's text and keeps its 48 dp target. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theResetLabelStartsAtTheTitleAndKeepsItsTarget() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64))
        assertResetAtTitleStartAndTallEnough()
        assertSupportingLineToControlGap("Up to 64 MB")
        assertOneLineAtTitleStart()
    }

    /** At the largest font the reset label starts at the title's text and keeps its 48 dp target. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun theResetLabelStartsAtTheTitleAtTheLargestFontInDark() {
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = 64), fontScale = LARGEST_FONT_SCALE)
        assertResetAtTitleStartAndTallEnough()
        assertSupportingLineToControlGap("Up to 64 MB")
    }

    /** In the two-pane list pane the reset label starts at the title's text and keeps its 48 dp target. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theResetLabelStartsAtTheTitleInTheListPane() {
        showHost()
        openSettings()
        plusNode().performClick()
        composeTestRule.waitForIdle()
        plusNode().performClick()
        composeTestRule.waitForIdle()
        assertResetAtTitleStartAndTallEnough()
        assertSupportingLineToControlGap("Up to 64 MB")
    }

    /** While typing on the outer screen the whole control stays above the keyboard. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theWholeControlStaysAboveTheKeyboardWhileTyping() {
        showSettingsPage()
        startTypingByTap()
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        dispatchInsets(statusBarPx = 0, keyboardPx = (KEYBOARD_HEIGHT_DP * pixelsPerDp).toInt())
        composeTestRule.waitForIdle()
        /** Bounds of the whole screen, in dp. */
        val root: DpRect = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        /** Bounds of the number cell, border included. */
        val number: DpRect = numberNode().getUnclippedBoundsInRoot()
        /** Bounds of the minus button. */
        val minus: DpRect = minusNode().getUnclippedBoundsInRoot()
        /** Bounds of the plus button. */
        val plus: DpRect = plusNode().getUnclippedBoundsInRoot()
        /** Top edge in dp of the keyboard. */
        val top: Float = root.bottom.value - KEYBOARD_HEIGHT_DP
        assertTrue("number cell bottom ${number.bottom} stays above keyboard top $top", number.bottom.value <= top + 0.5f)
        assertTrue("minus bottom ${minus.bottom} stays above keyboard top $top", minus.bottom.value <= top + 0.5f)
        assertTrue("plus bottom ${plus.bottom} stays above keyboard top $top", plus.bottom.value <= top + 0.5f)
        assertTrue("number cell stays inside the screen", sitsInside(number, root))
    }

    /** While typing at the largest font in dark the whole control stays above the keyboard. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun theWholeControlStaysAboveTheKeyboardAtTheLargestFontInDark() {
        showSettingsPage(fontScale = LARGEST_FONT_SCALE)
        rowNode().performScrollTo()
        composeTestRule.waitForIdle()
        startTypingByTap()
        replaceWholeDraft(TEST_DEVICE_MEMORY_MB.toString())
        dispatchInsets(statusBarPx = 0, keyboardPx = (KEYBOARD_HEIGHT_DP * pixelsPerDp).toInt())
        composeTestRule.waitForIdle()
        /** Bounds of the number cell, border included. */
        val number: DpRect = numberNode().getUnclippedBoundsInRoot()
        /** Bounds of the whole control, taken from the taller of the number cell and the two buttons. */
        val controlBottom: Float = maxOf(
            number.bottom.value,
            minusNode().getUnclippedBoundsInRoot().bottom.value,
            plusNode().getUnclippedBoundsInRoot().bottom.value,
        )
        /** Bounds of the whole screen, in dp. */
        val root: DpRect = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        /** Top edge in dp of the keyboard. */
        val top: Float = root.bottom.value - KEYBOARD_HEIGHT_DP
        assertTrue("whole control bottom $controlBottom stays above keyboard top $top", controlBottom <= top + 0.5f)
    }

    /** In tabletop posture the control keeps its one-line layout at the title's text and its pair centred. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTabletopFormKeepsTheControlInLineAtTheTitleAndThePairCentred() {
        /** Band the case hands the page after measuring the title. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        showSettingsPage(initial = TrackLevelMemoryLimit.Chosen(megabytes = TEST_DEVICE_MEMORY_MB), tabletopBandState = band)
        /** Middle in pixels of the title's own box. */
        val title: DpRect = titleBounds()
        val root: DpRect = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        /** Band over the title, widened to the crease floor as the player screen widens it. */
        val centrePx: Int = ((title.top.value + title.bottom.value) / 2f * pixelsPerDp).toInt()
        val halfPx: Int = (CREASE_FLOOR_WIDTH_PX / 2f).toInt()
        /** Bottom edge in pixels of the tabletop band the case hands over. */
        val bandBottomPx: Int = centrePx + halfPx
        composeTestRule.runOnIdle {
            band.value = TabletopBand(topPx = centrePx - halfPx, bottomPx = bandBottomPx)
        }
        composeTestRule.waitForIdle()
        assertOneLineAtTitleStart()
        assertNumberUnitPairCentred(editing = false, valueText = TEST_DEVICE_MEMORY_MB.toString())
        assertResetAtTitleStartAndTallEnough()
        assertSupportingLineToControlGap("Up to $TEST_DEVICE_MEMORY_MB MB")
        assertTrue(
            "title moves below the tabletop band",
            titleBounds().top.value >= bandBottomPx / pixelsPerDp - 0.5f,
        )
        assertTrue("the root stays on screen", root.bottom.value > 0f)
    }
}
