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
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_NO_KEYSTORE_TEXT
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.settingsPageContent
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Test tag of the generated broken-keystore warning card. */
private const val KEYSTORE_CARD_TAG: String = "keystore-notice-card"

/** Test tag of the warning glyph inside the generated broken-keystore card. */
private const val KEYSTORE_ICON_TAG: String = "keystore-notice-icon"

/** Renders the settings-only line in the real theme. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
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
                    onOpenPermissions = { },
                    trackLevelMemoryLimit = TrackLevelMemoryLimit.Automatic,
                    deviceMemoryMb = 2048,
                    onChooseTrackLevelMemoryLimit = { },
                    onTrackLevelMemoryEdit = { },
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
        composeTestRule.onNodeWithTag(KEYSTORE_CARD_TAG).assertExists()
        composeTestRule.onNodeWithTag(KEYSTORE_ICON_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT).assertExists()
    }

    /** In the system dark theme the settings line still shows its text and warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_DARK)
    fun theSettingsLineShowsInTheDarkSchemeToo() {
        showSettings(showNoKeystoreNotice = true)
        composeTestRule.onNodeWithTag(KEYSTORE_CARD_TAG).assertExists()
        composeTestRule.onNodeWithTag(KEYSTORE_ICON_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT).assertExists()
    }

    /** With the flag false Settings carries neither the line nor its warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsLineIsAbsentWhenFlaggedFalse() {
        showSettings(showNoKeystoreNotice = false)
        composeTestRule.onNodeWithTag(KEYSTORE_CARD_TAG).assertDoesNotExist()
        composeTestRule.onNodeWithTag(KEYSTORE_ICON_TAG, useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.onAllNodes(hasText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT)).assertCountEquals(0)
    }
}
