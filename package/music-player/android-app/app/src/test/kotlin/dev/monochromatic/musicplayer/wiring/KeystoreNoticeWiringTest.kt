// What:     `package dev.monochromatic.musicplayer.wiring` places the Robolectric Compose
//           cases that render the keystore notices in the generated window.
// Why:      The cases drive the real player host and read the Settings line a person meets.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Android's main looper runs the handler on which the process-wide notice owner posts each event.
// Why:      The case reports a keystore answer and idles the main looper before drawing the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Looper } from "android/os";
// ```
import android.os.Looper

// What:     Compose test imports supply the rule, matchers and assertions.
// Why:      The cases read what the composed screen shows instead of inspecting source.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertCountEquals, hasText, onNodeWithTag, onNodeWithText } from "compose/ui/test";
// ```
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText

// What:     The app imports name the host, fake engine, notice owner and the Settings line's wording.
// Why:      The cases render the real window and report the same keystore answers the app reports.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState, KeystoreNotices, PeakKeystoreAnswer, PlayerController,
//          ReportingAudioEngine, playerHost, playerTheme } from "dev/monochromatic/musicplayer";
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.KeystoreNotices
import dev.monochromatic.musicplayer.PeakKeystoreAnswer
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_NO_KEYSTORE_TEXT
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     `import org.robolectric.Shadows` gives the main looper to idle after a posted notice event.
// Why:      The notice owner posts onto the main handler, and the host reads the decision on its next frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shadowOf } from "robolectric";
// ```
import org.robolectric.Shadows.shadowOf

// What:     JUnit imports register the rule, cases and the Robolectric configuration.
// Why:      Each case runs the real Compose host on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rule, Test, RunWith, Config } from "junit";
// ```
import org.junit.FixMethodOrder
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.junit.runners.MethodSorters
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Test tag of the generated broken-keystore warning card. */
private const val KEYSTORE_CARD_TAG: String = "keystore-notice-card"

/** Test tag of the warning glyph inside the generated broken-keystore card. */
private const val KEYSTORE_ICON_TAG: String = "keystore-notice-icon"

/** Renders the Settings line in the generated window and reads what a listener meets. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
// What:     The cases run in name order so the launch-state keystore decision is read hidden before any answer.
// Why:      The process-wide decision latches the first real answer, so an earlier Opened answer would hide the line.
//
// In TS you'd write (pseudocode):
// 
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@FixMethodOrder(MethodSorters.NAME_ASCENDING)
class KeystoreNoticeWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Hands one keystore answer to the process-wide notice owner and waits for its decision. */
    private fun reportAnswer(answer: PeakKeystoreAnswer) {
        KeystoreNotices.reportKeystoreAnswer(answer)
        shadowOf(Looper.getMainLooper()).idle()
    }

    /** Shows the real host with the no-keystore line according to [showNoKeystoreNotice], then opens Settings. */
    private fun showSettings(showNoKeystoreNotice: Boolean) {
        if (showNoKeystoreNotice) {
            reportAnswer(PeakKeystoreAnswer.Unreachable)
        }
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = PlayerController(ReportingAudioEngine()),
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                )
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.openSettings()
    }

    /** The settings line shows its text and warning icon, and is absent when no keystore answered. */
    @Test(timeout = CASE_LIMIT_MS)
    fun bTheSettingsLineShowsTextAndWarningIconOnlyWhenUnreachable() {
        showSettings(showNoKeystoreNotice = true)
        composeTestRule.onNodeWithTag(KEYSTORE_CARD_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(KEYSTORE_ICON_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT, useUnmergedTree = true).assertExists()
    }

    /** In the system dark theme the settings line still shows its text and warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun cTheSettingsLineShowsInTheDarkSchemeToo() {
        showSettings(showNoKeystoreNotice = true)
        composeTestRule.onNodeWithTag(KEYSTORE_CARD_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(KEYSTORE_ICON_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT, useUnmergedTree = true).assertExists()
    }

    /** In a launch whose keystore has not answered, Settings carries neither the line nor its warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTheSettingsLineIsAbsentUntilTheKeystoreIsUnreachable() {
        showSettings(showNoKeystoreNotice = false)
        composeTestRule.onNodeWithTag(KEYSTORE_CARD_TAG, useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.onNodeWithTag(KEYSTORE_ICON_TAG, useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.onAllNodes(hasText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT), useUnmergedTree = true)
            .assertCountEquals(0)
    }
}
