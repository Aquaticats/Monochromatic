// What:     `package dev.monochromatic.musicplayer.wiring` places the Robolectric Compose case that renders the
//           read-only folder Settings line.
// Why:      The line stays in Settings after the in-window notice placements were taken out (D147), and this case
//           pins its title, link target, no warning icon and no initial focus.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Compose runtime's `MutableState` and `mutableStateOf` hold the line's notice between updates.
// Why:      The mounted Settings page reads the notice state and redraws when the case sets it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState } from "react";
// ```
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf

// What:     Compose's test matchers, actions and bounds helpers find the line and press its link.
// Why:      The case checks the link's 48 dp target and that pressing it hands over the help address.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag, getUnclippedBoundsInRoot, performClick, isFocused, assertCountEquals } from "compose/ui/test";
// ```
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.DpRect
import dev.monochromatic.musicplayer.READ_ONLY_FOLDER_NOTICE_ACTION_TARGET
import dev.monochromatic.musicplayer.SETTINGS_KEYSTORE_NOTICE_ICON_TAG
import dev.monochromatic.musicplayer.SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG
import dev.monochromatic.musicplayer.SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.readOnlyFolderNotice
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.settingsPageContent
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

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

// What:     `class ReadOnlyFolderNoticeWiringTest` renders the Settings line that states a read-only folder.
// Why:      The line remains the only in-window sign of the situation, so its title, no warning sign, 48 dp link and
//           callback must hold in composition.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("read-only folder notice wiring", () => { /* the Settings line case */ });
// ```
/** Renders the read-only folder Settings line. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class ReadOnlyFolderNoticeWiringTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Notice the mounted Settings scene draws, or null when it draws none. */
    private val settingsNoticeState: MutableState<ReadOnlyFolderNotice?> = mutableStateOf(null)

    /** Learn more sink of the mounted Settings scene. */
    private val settingsLearnSink: MutableState<(String) -> Unit> = mutableStateOf(value = { })

    /** Whether the Settings scene has already mounted its composition. */
    private var settingsMounted: Boolean = false

    /** Template lines the Settings rows need, one invented line per template. */
    private val templateLines: Map<TemplateKind, String> =
        TemplateKind.entries.associateWith { kind -> "line of ${kind.name}" }

    /** Shows the Settings page with the read-only line for [notice]. */
    private fun showSettings(notice: ReadOnlyFolderNotice, onLearnMore: (String) -> Unit = { }) {
        if (!settingsMounted) {
            settingsMounted = true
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
                        readOnlyFolderNotice = settingsNoticeState.value,
                        onLearnMoreReadOnlyFolder = { url -> settingsLearnSink.value(url) },
                    )
                }
            }
        }
        composeTestRule.runOnIdle {
            settingsNoticeState.value = notice
            settingsLearnSink.value = onLearnMore
        }
        composeTestRule.waitForIdle()
    }

    /** The Settings line shows the title and its Learn more link with a 48 dp target and no warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsLineShowsTheTitleAndTheSameLinkWithoutAWarningSign() {
        /** Notice whose title and link the Settings line carries. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.SHARED_FOLDER,
            versionName = BUILD_VERSION,
        )
        /** URLs the Settings line's Learn more action passed. */
        val learned: MutableList<String> = mutableListOf()
        showSettings(notice = notice, onLearnMore = { url -> learned += url })
        composeTestRule.onNodeWithTag(SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG, useUnmergedTree = true).assertDoesNotExist()
        /** Bounds of the Settings line's Learn more target. */
        val link: DpRect = composeTestRule
            .onNodeWithTag(SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Minimum bound the action target must reach in both axes. */
        val minimum: Float = READ_ONLY_FOLDER_NOTICE_ACTION_TARGET.value
        assertTrue("the Settings Learn more link is at least 48 dp wide", (link.right - link.left).value >= minimum)
        assertTrue("the Settings Learn more link is at least 48 dp tall", (link.bottom - link.top).value >= minimum)
        composeTestRule.onNodeWithTag(SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG, useUnmergedTree = true)
            .performClick()
        composeTestRule.waitForIdle()
        assertEquals(listOf(notice.helpPageUrl), learned)
        composeTestRule.onAllNodes(isFocused()).assertCountEquals(0)
    }
}
