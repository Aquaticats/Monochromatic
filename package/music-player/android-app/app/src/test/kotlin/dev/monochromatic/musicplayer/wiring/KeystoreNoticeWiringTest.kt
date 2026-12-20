// What:     `package dev.monochromatic.musicplayer.wiring` places the Robolectric Compose
//           cases that render the keystore notices.
// Why:      They show that each notice appears with both a shape and its text in the
//           existing feedback overlay and in Settings, and that it follows the theme.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Compose test imports supply the rule, node matchers, and assertions.
// Why:      The cases read what the composed screen shows instead of inspecting source.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, onNodeWithText } from "compose/ui/test";
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import dev.monochromatic.musicplayer.FEEDBACK_ICON_TAG
import dev.monochromatic.musicplayer.SETTINGS_KEYSTORE_NOTICE_ICON_TAG
import dev.monochromatic.musicplayer.SETTINGS_KEYSTORE_NOTICE_TAG
import dev.monochromatic.musicplayer.feedbackOverlay
import dev.monochromatic.musicplayer.keystoreFeedbackMessages
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.settingsPageContent
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_NO_KEYSTORE_TEXT
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecision
import dev.monochromatic.musicplayer.core.TemplateKind
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Qualifiers of a folded cover in the system's light theme. */
private const val LIGHT_COVER: String = "w411dp-h891dp-xxhdpi"

/** Qualifiers of a folded cover in the system's dark theme. */
private const val DARK_COVER: String = "w411dp-h891dp-night-xxhdpi"

// What:     `class KeystoreNoticeWiringTest` renders the settings line and overlay notices.
// Why:      Both surfaces must show each state through text and a warning shape, and the
//           settings line must appear only when its decision flag is true.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("keystore notice wiring", () => { /* rendered cases */ });
// ```
/** Renders the settings-only line and the player notice pill in the real theme. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = LIGHT_COVER)
class KeystoreNoticeWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Template lines the Settings rows need, one invented line per template. */
    private val templateLines: Map<TemplateKind, String> =
        TemplateKind.entries.associateWith { kind -> "line of ${kind.name}" }

    /** Shows the Settings page with or without the no-keystore line. */
    private fun showSettings(showNoKeystoreNotice: Boolean) {
        composeTestRule.setContent {
            playerTheme {
                settingsPageContent(
                    templateLines = templateLines,
                    autoPlayOnSelect = true,
                    onToggleAutoPlay = { },
                    onBack = { },
                    onOpenTemplate = { },
                    onOpenLicenses = { },
                    showNoKeystoreNotice = showNoKeystoreNotice,
                )
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The settings line shows its text and warning icon, and is absent when its flag is false. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsLineShowsTextAndWarningIconOnlyWhenFlagged() {
        showSettings(showNoKeystoreNotice = true)
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_TAG).assertExists()
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT).assertExists()
    }

    /** In the system dark theme the settings line still shows its text and warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = DARK_COVER)
    fun theSettingsLineShowsInTheDarkSchemeToo() {
        showSettings(showNoKeystoreNotice = true)
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_TAG).assertExists()
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT).assertExists()
    }

    /** With the flag false Settings carries neither the line nor its warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsLineIsAbsentWhenFlaggedFalse() {
        showSettings(showNoKeystoreNotice = false)
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_TAG).assertDoesNotExist()
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG, useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.onAllNodes(hasText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT)).assertCountEquals(0)
    }

    /** Both player notices draw their warning shape beside their text in the overlay. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayerNoticesDrawWarningShapeAndText() {
        /** Decision showing both Android-reachable player notices at once. */
        val decision = KeystoreNoticeDecision(measuringAgain = true, lastTrackNotReopened = true)
        composeTestRule.setContent {
            playerTheme {
                MaterialTheme {
                    feedbackOverlay(
                        messages = keystoreFeedbackMessages(decision),
                        onDismiss = { },
                        onAction = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onAllNodesWithTag(FEEDBACK_ICON_TAG, useUnmergedTree = true).assertCountEquals(2)
        composeTestRule.onAllNodes(hasText("Measuring again:", substring = true)).assertCountEquals(1)
        composeTestRule.onAllNodes(hasText("The last track couldn't be reopened")).assertCountEquals(1)
    }
}
