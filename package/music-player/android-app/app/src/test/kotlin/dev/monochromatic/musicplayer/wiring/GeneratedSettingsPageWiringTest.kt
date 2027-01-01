// Wiring cases of the generated Settings page (D211, D213): the list is one screen-reader and keyboard stop,
// the volume slider speaks its name, value and steps, and the memory number is a value picker with its range.
// What:     `package ...wiring` places this Robolectric Compose test beside the other rendered app tests.
// Why:      the real player host draws the generated Settings page for a listener.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertExists
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Device memory in whole megabytes the memory controls bound their range to. */
private const val TEST_DEVICE_MEMORY_MB: Int = 2048

/** Spoken name of the Settings list stop. */
private const val SETTINGS_LIST_NAME: String = "Settings"

/** Spoken name of the volume slider. */
private const val VOLUME_SLIDER_NAME: String = "Volume"

/** Spoken name of the memory number at Automatic's size on this device. */
private const val MEMORY_NUMBER_NAME: String = "Memory for track levels, 16 MB"

/** Renders the real host and checks the generated Settings page through what a listener meets. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedSettingsPageWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context whose preference file holds the settings. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case with known stored settings and an idle sweep. */
    @Before
    fun resetState() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SessionStore.saveAppVolumePercent(context, percent = 100)
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SweepProgress.reset()
    }

    /** Shows the real host with the test's device memory and waits for its first frames. */
    private fun showHost() {
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = PlayerController(ReportingAudioEngine()),
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    deviceMemoryMb = TEST_DEVICE_MEMORY_MB,
                )
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The Settings list is one keyboard stop named Settings; End and Enter open the last row's page. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsListIsOneKeyboardStopNamedSettings() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNodeWithTag("list-focus", useUnmergedTree = true).assertExists()
        composeTestRule.onNode(hasContentDescription(SETTINGS_LIST_NAME))
            .assertExists()
            .requestFocus()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.MoveEnd) }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Back to Settings").assertExists()
    }

    /** TalkBack meets the volume slider once with its name, percentage, range and five-percent steps. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theVolumeSliderSpeaksItsNameValueAndSteps() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNodeWithContentDescription(VOLUME_SLIDER_NAME).assertExists()
        val slider = composeTestRule.onNodeWithContentDescription(VOLUME_SLIDER_NAME).fetchSemanticsNode()
        assertEquals(
            "the slider speaks its percentage",
            "100%",
            slider.config.getOrNull(SemanticsProperties.StateDescription),
        )
        val range = slider.config.getOrNull(SemanticsProperties.ProgressBarRangeInfo)
        assertEquals(100f, range?.current ?: Float.NaN)
        assertEquals(0f..100f, range?.range)
        assertEquals(19, range?.steps ?: -1)
        val actions = slider.config.getOrNull(SemanticsActions.CustomActions) ?: emptyList()
        assertEquals(listOf("Increase", "Decrease"), actions.map { action -> action.label })
    }

    /** TalkBack meets the memory number as a value picker named with its value and bounded by the device. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMemoryNumberIsAValuePickerWithItsRange() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNode(hasText("Memory for track levels", substring = true)).assertExists()
        composeTestRule.onNodeWithContentDescription(MEMORY_NUMBER_NAME).assertExists()
        composeTestRule.onNodeWithContentDescription(MEMORY_NUMBER_NAME)
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.ValuePicker))
        val number = composeTestRule.onNodeWithContentDescription(MEMORY_NUMBER_NAME).fetchSemanticsNode()
        assertEquals("16 MB", number.config.getOrNull(SemanticsProperties.StateDescription))
        val range = number.config.getOrNull(SemanticsProperties.ProgressBarRangeInfo)
        assertEquals(16f, range?.current ?: Float.NaN)
        assertEquals(1f..TEST_DEVICE_MEMORY_MB.toFloat(), range?.range)
    }
}
