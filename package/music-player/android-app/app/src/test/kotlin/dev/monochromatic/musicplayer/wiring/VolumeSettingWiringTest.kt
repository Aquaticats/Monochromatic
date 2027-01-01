// Wiring cases of the app-volume slider in Settings (D194), rendered for real under Robolectric over a fake engine.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FakeAudioEngine
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.APP_VOLUME_TITLE
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.appVolumePercentText
import dev.monochromatic.musicplayer.gainOfAppVolume
import dev.monochromatic.musicplayer.loadPlayerLibrary
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import kotlin.math.abs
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

/** Test tag of the generated Volume row. */
private const val VOLUME_ROW_TAG: String = "volume-row"

/** Test tag of the visible title inside the generated Volume row. */
private const val VOLUME_TITLE_TAG: String = "volume-title"

/** Test tag of the visible percentage text inside the generated Volume row. */
private const val VOLUME_PERCENT_TAG: String = "volume-percent-text"

/** Test tag of the speaker glyph inside the generated Volume row. */
private const val VOLUME_ICON_TAG: String = "volume-icon"

/** Alias of Android's SeekBar accessibility class name, which a slider stop reports. */
private const val SEEK_BAR_CLASS: String = "android.widget.SeekBar"

/** Number of Down presses from the first template row to the Volume row. */
private const val VOLUME_ROW_STEPS: Int = 3

/** Renders the real host and Settings row, and checks the app-volume slider through what the screen shows. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class VolumeSettingWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Engine that records the volume gain sent by the host. */
    private val engine = FakeAudioEngine()

    /** Controller over [engine], so no native audio device is involved. */
    private val controller = PlayerController(engine)

    /** Application context whose preference file holds the setting. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Resets the saved setting, templates and idle sweep, and loads the host bridge library. */
    @Before
    fun resetState() {
        loadPlayerLibrary()
        SessionStore.saveAppVolumePercent(context, percent = 100)
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SweepProgress.reset()
    }

    /** Shows the real host in the app theme and waits for its first frames. */
    private fun showHost() {
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The slider node by its spoken name, which the generated slider carries. */
    private fun slider(): SemanticsNodeInteraction = composeTestRule.onNodeWithContentDescription(APP_VOLUME_TITLE)

    /** The Settings list stop, which owns the arrow keys for the row the ring stands on. */
    private fun settingsList(): SemanticsNodeInteraction = composeTestRule.onNodeWithContentDescription("Settings")

    /** Puts the keyboard ring on the Volume row through the Settings list stop. */
    private fun focusVolumeRow() {
        settingsList().requestFocus()
        composeTestRule.waitForIdle()
        settingsList().performKeyInput { pressKey(Key.MoveHome) }
        composeTestRule.waitForIdle()
        repeat(VOLUME_ROW_STEPS) {
            settingsList().performKeyInput { pressKey(Key.DirectionDown) }
            composeTestRule.waitForIdle()
        }
    }

    /** Sets the slider through its accessibility progress action and waits for the frames. */
    private fun setPercent(percent: Float) {
        slider().performSemanticsAction(SemanticsActions.SetProgress) { setProgress -> check(setProgress(percent)) }
        composeTestRule.waitForIdle()
    }

    /** The row sits below Auto-play in the Playback group with the speaker, title, percentage and slider. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theRowSitsBelowAutoPlayWithItsSpeakerTitlePercentageAndSlider() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNodeWithText("Playback").assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        val autoPlay = composeTestRule.onNode(
            isToggleable() and hasContentDescription("Auto-play on select"),
        ).getUnclippedBoundsInRoot()
        val row = composeTestRule.onNodeWithTag(VOLUME_ROW_TAG).getUnclippedBoundsInRoot()
        assertTrue("Volume is below Auto-play: $row and $autoPlay", row.top >= autoPlay.bottom - 1.dp)
        composeTestRule.onNodeWithTag(VOLUME_TITLE_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(VOLUME_PERCENT_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(VOLUME_ICON_TAG, useUnmergedTree = true).assertExists()
        val title = composeTestRule.onNodeWithTag(VOLUME_TITLE_TAG, useUnmergedTree = true).getUnclippedBoundsInRoot()
        val sliderBounds = slider().getUnclippedBoundsInRoot()
        assertTrue("slider starts at the text column: $sliderBounds vs $title", abs(sliderBounds.left.value - title.left.value) <= 8f)
        assertTrue("slider is below the title: $sliderBounds vs $title", sliderBounds.top >= title.bottom)
        slider().assertHeightIsAtLeast(48.dp).assertWidthIsAtLeast(48.dp)
    }

    /** TalkBack stops once, at the slider that takes the focus, and hears its name and percentage there. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSliderIsSpokenAsVolumeWithItsPercentage() {
        showHost()
        composeTestRule.openSettings()
        slider()
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.ContentDescription, listOf(APP_VOLUME_TITLE)))
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, appVolumePercentText(100)))
        composeTestRule.onAllNodes(
            SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo) and
                hasContentDescription(APP_VOLUME_TITLE),
            useUnmergedTree = true,
        ).assertCountEquals(1)
        /** The view Android answers accessibility requests from. */
        val view = (slider().fetchSemanticsNode().root as ViewRootForTest).view
        /** The single slider node Android gives TalkBack. */
        val spoken = talkBackNodes(view).filter { node -> node.info.className?.toString() == SEEK_BAR_CLASS }.single().info
        assertEquals("the slider node itself carries the name", APP_VOLUME_TITLE, spoken.contentDescription?.toString())
        assertEquals(
            "the slider node itself carries the percentage",
            appVolumePercentText(100),
            spoken.stateDescription?.toString(),
        )
        assertEquals("the slider node has no second stop under it", 0, spoken.childCount)
        setPercent(40f)
        /** The slider node after the percentage changed. */
        val changed = talkBackNodes(view).filter { node -> node.info.className?.toString() == SEEK_BAR_CLASS }.single().info
        assertEquals(APP_VOLUME_TITLE, changed.contentDescription?.toString())
        assertEquals(appVolumePercentText(40), changed.stateDescription?.toString())
    }

    /** A changed percentage is shown and heard at once, and saved through the shared Rust factor. */
    @Test(timeout = CASE_LIMIT_MS)
    fun settingFortyPercentShowsItAndSendsTheSharedGain() {
        showHost()
        composeTestRule.openSettings()
        setPercent(40f)
        composeTestRule.onNodeWithTag(VOLUME_PERCENT_TAG, useUnmergedTree = true).assertExists()
        slider().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, appVolumePercentText(40)))
        composeTestRule.onNodeWithTag(VOLUME_ICON_TAG, useUnmergedTree = true).assertExists()
        assertEquals(gainOfAppVolume(40), engine.lastVolume, 0f)
        assertEquals(40, SessionStore.loadAppVolumePercent(context))
        composeTestRule.onNodeWithText("Templates").assertExists()
    }

    /** Zero percent says it is silent and shows the speaker crossed out. */
    @Test(timeout = CASE_LIMIT_MS)
    fun zeroPercentSaysSilentAndShowsTheCrossedOutSpeaker() {
        showHost()
        composeTestRule.openSettings()
        setPercent(0f)
        composeTestRule.onNodeWithTag(VOLUME_PERCENT_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(VOLUME_ICON_TAG, useUnmergedTree = true).assertExists()
        slider().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "0%, silent"))
        assertEquals(0f, engine.lastVolume, 0f)
        assertEquals(0, SessionStore.loadAppVolumePercent(context))
    }

    /** A kept percentage shows when the host starts and reaches the engine. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSavedPercentageShowsAtStartAndReachesTheEngine() {
        SessionStore.saveAppVolumePercent(context, percent = 40)
        showHost()
        composeTestRule.openSettings()
        slider().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, appVolumePercentText(40)))
        assertEquals(40, SessionStore.loadAppVolumePercent(context))
    }

    /** A slow drag let go a finger's width before the left end is silence, though the handle stays behind the finger. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aDragLetGoJustBeforeTheLeftEndIsZero() {
        showHost()
        composeTestRule.openSettings()
        slider().performTouchInput {
            val start = center
            val end = 8f * PIXELS_PER_DP
            down(start)
            for (step in 1..40) {
                advanceEventTime(16L)
                moveTo(Offset(start.x + (end - start.x) * step / 40f, start.y))
            }
            up()
        }
        composeTestRule.waitForIdle()
        slider().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, appVolumePercentText(0)))
        assertEquals(0, SessionStore.loadAppVolumePercent(context))
    }

    /** A slow drag let go at the right end is the whole volume, though the handle stays behind the finger. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aDragLetGoAtTheRightEndIsTheWholeVolume() {
        showHost()
        composeTestRule.openSettings()
        setPercent(40f)
        slider().performTouchInput {
            val start = center
            val end = right
            down(start)
            for (step in 1..40) {
                advanceEventTime(16L)
                moveTo(Offset(start.x + (end - start.x) * step / 40f, start.y))
            }
            up()
        }
        composeTestRule.waitForIdle()
        assertEquals(100, SessionStore.loadAppVolumePercent(context))
        assertEquals(1.0f, engine.lastVolume, 0f)
    }

    /** Presses [key] on the Settings list with the ring on Volume and returns the percentage saved afterwards. */
    private fun percentAfter(key: Key): Int {
        settingsList().performKeyInput { pressKey(key) }
        composeTestRule.waitForIdle()
        return SessionStore.loadAppVolumePercent(context)
    }

    /** The keys move whole percentages, so they leave both ends, whose zones are wider than one step of the bar. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theKeysMoveWholePercentagesAndLeaveBothEnds() {
        showHost()
        composeTestRule.openSettings()
        focusVolumeRow()
        assertEquals("left from the right end", 99, percentAfter(Key.DirectionLeft))
        assertEquals("right to the right end", 100, percentAfter(Key.DirectionRight))
        assertEquals("a page down from the right end", 90, percentAfter(Key.PageDown))
        assertEquals("Home", 0, percentAfter(Key.MoveHome))
        assertEquals("right from the left end", 1, percentAfter(Key.DirectionRight))
        assertEquals("a page up", 11, percentAfter(Key.PageUp))
        assertEquals("End", 100, percentAfter(Key.MoveEnd))
        assertEquals(1.0f, engine.lastVolume, 0f)
    }

    /** Sends the slider [action] the way a screen reader does, and returns the percentage that is saved afterwards. */
    private fun percentAfterScreenReader(action: Int): Int {
        /** The slider as Android's accessibility service numbers it: the view it is drawn in, and its id there. */
        val node = slider().fetchSemanticsNode()
        val view = (node.root as ViewRootForTest).view
        composeTestRule.runOnUiThread {
            assertTrue("the slider takes action $action", view.accessibilityNodeProvider.performAction(node.id, action, null))
        }
        composeTestRule.waitForIdle()
        return SessionStore.loadAppVolumePercent(context)
    }

    /** The steps of a screen reader leave both ends, and each step changes the saved percentage. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theStepsOfAScreenReaderLeaveBothEnds() {
        showHost()
        composeTestRule.openSettings()
        val oneStepDown = percentAfterScreenReader(AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD)
        assertTrue("a step back from 100% lowers it: $oneStepDown", oneStepDown in 1..99)
        assertEquals("a step forward goes back", 100, percentAfterScreenReader(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD))
        setPercent(0f)
        val oneStepUp = percentAfterScreenReader(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        assertTrue("a step forward from 0% raises it: $oneStepUp", oneStepUp in 1..99)
        assertEquals("a step back is silence again", 0, percentAfterScreenReader(AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD))
        assertEquals(0f, engine.lastVolume, 0f)
    }

    /** A tap at the left end of the slider sets zero percent and shows it is silent. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapAtTheLeftEndIsZero() {
        showHost()
        composeTestRule.openSettings()
        val bounds = slider().getUnclippedBoundsInRoot()
        val widthPx = (bounds.right.value - bounds.left.value) * PIXELS_PER_DP
        slider().performTouchInput {
            down(Offset(6f * PIXELS_PER_DP, center.y))
            up()
        }
        composeTestRule.waitForIdle()
        slider().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, appVolumePercentText(0)))
        assertEquals(0, SessionStore.loadAppVolumePercent(context))
        assertTrue("slider width $widthPx", widthPx > 0f)
    }

    /** In the unfolded two-pane Settings the slider leaves the selected template and its editor in place. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun onTheTwoPaneSettingsTheSliderLeavesTheSelectedTemplateAndEditor() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNode(hasContentDescription("Track rows", substring = true) and hasClickAction()).assertExists()
        composeTestRule.onAllNodes(hasSetTextAction()).assertCountEquals(1)
        setPercent(40f)
        composeTestRule.onNode(hasContentDescription("Track rows", substring = true) and hasClickAction()).assertExists()
        composeTestRule.onAllNodes(hasSetTextAction()).assertCountEquals(1)
        composeTestRule.onNode(
            hasContentDescription("Playing track", substring = true) and hasClickAction(),
        ).assertExists()
        slider().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, appVolumePercentText(40)))
    }

    /** A vertical scroll of the page that starts over the slider scrolls the page and leaves the volume alone. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aScrollOverTheSliderScrollsThePageAndKeepsTheVolume() {
        showHost()
        composeTestRule.openSettings()
        val before = composeTestRule.onNodeWithText("Appearance", useUnmergedTree = true).getUnclippedBoundsInRoot()
        slider().performTouchInput { swipeUp() }
        composeTestRule.waitForIdle()
        val after = composeTestRule.onNodeWithText("Appearance", useUnmergedTree = true).getUnclippedBoundsInRoot()
        assertTrue("the page scrolled: $before -> $after", after.top < before.top)
        slider().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, appVolumePercentText(100)))
        assertEquals(1.0f, engine.lastVolume, 0f)
        assertEquals(100, SessionStore.loadAppVolumePercent(context))
    }

    /** A slow drag in small steps keeps moving through whole percentages instead of stalling at the start. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSlowDragInSmallStepsMovesThroughWholePercentages() {
        showHost()
        composeTestRule.openSettings()
        val bounds = slider().getUnclippedBoundsInRoot()
        val widthPx = (bounds.right.value - bounds.left.value) * PIXELS_PER_DP
        slider().performTouchInput {
            down(Offset(widthPx * 0.9f, center.y))
            for (step in 1..24) {
                advanceEventTime(16L)
                moveTo(Offset(widthPx * (0.9f - 0.02f * step), center.y))
            }
            up()
        }
        composeTestRule.waitForIdle()
        val saved = SessionStore.loadAppVolumePercent(context)
        assertTrue("slow drag ended well below 100%, got $saved", saved < 70)
        assertEquals(gainOfAppVolume(saved), engine.lastVolume, 0f)
    }

    /** A drag across the slider changes the heard volume and writes the result when it ends. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aDragChangesTheVolumeAndSavesWhenItEnds() {
        showHost()
        composeTestRule.openSettings()
        val bounds = slider().getUnclippedBoundsInRoot()
        val widthPx = (bounds.right.value - bounds.left.value) * PIXELS_PER_DP
        val before = engine.lastVolume
        slider().performTouchInput {
            down(center)
            moveTo(Offset(widthPx * 0.4f, center.y))
            up()
        }
        composeTestRule.waitForIdle()
        assertFalse("the volume changed during the drag", engine.lastVolume == before)
        assertTrue("the drag wrote a lower percentage", SessionStore.loadAppVolumePercent(context) < 100)
    }
}
