// What:     `package dev.monochromatic.musicplayer.wiring` places the Robolectric Compose case that renders the
//           read-only folder Settings line in the generated window.
// Why:      The line stays in Settings after the in-window notice placements were taken out (D147), and this case
//           pins its title, link target, no warning icon and no initial focus through the real host.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `Intent` names the help page request the Learn more target starts.
// Why:      The case checks the address the person's browser is handed.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Intent } from "android/content";
// ```
import android.content.Intent

// What:     `ComponentActivity` is the empty activity the Android Compose rule hosts.
// Why:      The host's Learn more action starts an activity from this context, whose shadow records it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentActivity } from "androidx/activity";
// ```
import androidx.activity.ComponentActivity

// What:     Compose's test matchers, actions and bounds helpers find the line and press its link.
// Why:      The case checks the link's 48 dp target and that pressing it hands over the help address.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag, getUnclippedBoundsInRoot, performClick, isFocused } from "compose/ui/test";
// ```
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.DpRect

// What:     The app imports name the host, the notice state the Settings page reads and the notice wording.
// Why:      The case renders the real window and sets the same process state the host reads on a phone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState, MusicFolderSettingsLine, PlayerController, ReportingAudioEngine,
//          SessionStore, SweepProgress, playerHost, playerTheme } from "dev/monochromatic/musicplayer";
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.MusicFolderSettingsLine
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation
import dev.monochromatic.musicplayer.core.readOnlyFolderNotice
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     `ApplicationProvider` and `shadowOf` give the application context and its recorded activity starts.
// Why:      The host starts the help page with the activity context, and the shadow reports the intent it sent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "@androidx/test/core";
// import { shadowOf } from "robolectric";
// ```
import androidx.test.core.app.ApplicationProvider
import org.robolectric.Shadows.shadowOf

// What:     JUnit imports register the rule, assertions, reset hook and the Robolectric configuration.
// Why:      Each case runs the real Compose host on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { After, Before, Assert, Rule, Test, RunWith, Config } from "junit";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val BUILD_VERSION: String = "0.1.21"` is the invented build version the case builds its
//           help address with.
// Why:      The help address names the release tag, so the expected URL uses this known value.
//
// In TS you'd write (pseudocode):
// ```ts
// const BUILD_VERSION = "0.1.21";
// ```
/** Invented version name the case builds the notice with. */
private const val BUILD_VERSION: String = "0.1.21"

/** Smallest side in dp of every touch target. */
private const val TOUCH_TARGET_DP: Float = 48f

/** Test tag of the generated broken-keystore warning card, which the read-only line must not draw. */
private const val KEYSTORE_CARD_TAG: String = "keystore-notice-card"

// What:     `class ReadOnlyFolderNoticeWiringTest` renders the Settings line that states a read-only folder.
// Why:      The line remains the only in-window sign of the situation, so its title, no warning sign, 48 dp link and
//           help request must hold in the generated window.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("read-only folder notice wiring", () => { /* the Settings line case */ });
// ```
/** Renders the read-only folder Settings line in the real host. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class ReadOnlyFolderNoticeWiringTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context whose saved settings the host reads. */
    private val context: android.app.Application = ApplicationProvider.getApplicationContext()

    /** Starts each case with known saved settings and an idle sweep. */
    @Before
    fun setUp() {
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        MusicFolderSettingsLine.notice.value = null
    }

    /** Leaves no read-only line behind for another case of this process. */
    @After
    fun tearDown() {
        MusicFolderSettingsLine.notice.value = null
    }

    /** Shows the real host with [notice] as the open folder's read-only line, then opens Settings. */
    private fun showSettings(notice: ReadOnlyFolderNotice) {
        MusicFolderSettingsLine.notice.value = notice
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

    /** The Settings line shows the title and its Learn more link with a 48 dp target and no warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsLineShowsTheTitleAndTheSameLinkWithoutAWarningSign() {
        /** Notice whose title and link the Settings line carries. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.SHARED_FOLDER,
            versionName = BUILD_VERSION,
        )
        showSettings(notice = notice)
        composeTestRule.onNodeWithText(notice.title, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(KEYSTORE_CARD_TAG, useUnmergedTree = true).assertDoesNotExist()
        /** Bounds of the Settings line's Learn more target. */
        val link: DpRect = composeTestRule
            .onNodeWithContentDescription("Learn more", useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        assertTrue("the Settings Learn more link is at least 48 dp wide", (link.right - link.left).value >= TOUCH_TARGET_DP)
        assertTrue("the Settings Learn more link is at least 48 dp tall", (link.bottom - link.top).value >= TOUCH_TARGET_DP)
        composeTestRule.onNodeWithContentDescription("Learn more", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        /** Request the Learn more target sent to open the help page, or null when none was sent. */
        val opened: Intent? = shadowOf(composeTestRule.activity).nextStartedActivity
        assertEquals("the help page is opened", notice.helpPageUrl, opened?.dataString)
        composeTestRule.onNodeWithContentDescription("Learn more", useUnmergedTree = true).assertIsNotFocused()
    }
}
