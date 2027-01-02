// What:     `package dev.monochromatic.musicplayer` places the window's Settings list beside the host that calls it.
// Why:      The list is generated; each setting's value is the host's.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.unit.LayoutDirection
import dev.monochromatic.musicplayer.core.APP_VOLUME_FINGER_ZONE_DP
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_NO_KEYSTORE_TEXT
import dev.monochromatic.musicplayer.core.LICENSES_ROW_SUPPORTING_TEXT
import dev.monochromatic.musicplayer.core.PERMISSIONS_ROW_SUPPORTING_TEXT
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.appVolumePercentText
import dev.monochromatic.musicplayer.core.autoPlayOnSelectSupportingText
import dev.monochromatic.musicplayer.core.trackLevelMemorySupportingLine
import dev.monochromatic.musicplayer.generated.Focus
import dev.monochromatic.musicplayer.generated.S_SettingsTemplateRow

// What:     `private const val SETTINGS_BACK_SPOKEN_NAME: String = "Back to player"` names the Back target.
// Why:      TalkBack says where the Back arrow leads on Android, as the hand-written Settings page said.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_BACK_SPOKEN_NAME = 'Back to player';
// ```
/** Spoken name of the Settings page Back target on Android. */
private const val SETTINGS_BACK_SPOKEN_NAME: String = "Back to player"

// What:     `private const val SETTINGS_VOLUME_ARROW_STEP: Int = 1` is what Left and Right move the Volume by.
// Why:      Android's volume row moves by one whole percent from the keyboard, unlike the desktop's five.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_VOLUME_ARROW_STEP = 1;
// ```
/** Percentages Left and Right move the Volume by on Android. */
private const val SETTINGS_VOLUME_ARROW_STEP: Int = 1

// What:     `private const val SETTINGS_VOLUME_STEP: Int = 5` is what TalkBack's increment and decrement move by.
// Why:      Android's slider has always stepped by a twentieth of its range, five whole percent, like the desktop.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_VOLUME_STEP = 5;
// ```
/** Percentages a TalkBack volume step moves by. */
private const val SETTINGS_VOLUME_STEP: Int = 5

// What:     `private fun slintSettingsRowsOf(templates)` builds the Settings template rows from the saved templates.
// Why:      The generated Settings page lists each template with its applied line.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintSettingsRowsOf(templates): S_SettingsTemplateRow[] { return TemplateKind.entries.map(...); }
// ```
/** Returns one Settings row for each template kind, with its label and applied line. */
private fun slintSettingsRowsOf(lines: Map<TemplateKind, String>): List<S_SettingsTemplateRow> =
    TemplateKind.entries.map { kind ->
        S_SettingsTemplateRow(
            icon = if (kind == TemplateKind.TRACK_ROWS) "queue_music" else "play_circle",
            label = kind.label,
            line = lines[kind].orEmpty(),
        )
    }

// What:     `fun wholeWindowSettings(window, ...)` hands the values of the Settings list over and takes its changes.
// Why:      The host saves them and acts on them.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowSettings(window, ...): void { useEffect(() => { /* write each property that differs */ }); }
// ```
/** Hands the Settings list's values to [window] and sends its changes to the host. */
@Composable
internal fun wholeWindowSettings(
    // The generated window.
    window: WholeWindow,
    // What each template writes for an example song.
    templateLines: Map<TemplateKind, String>,
    // Whether the wide Settings list is beside another pane, so the chosen row reports selected.
    settingsIsWide: Boolean,
    // Whether choosing a song starts it.
    autoPlayOnSelect: Boolean,
    // Switches that.
    onToggleAutoPlay: () -> Unit,
    // Template the wide list shows as chosen.
    selectedTemplate: TemplateKind,
    // Opens one template's editor when a row is tapped narrow.
    onOpenTemplate: (TemplateKind) -> Unit,
    // Chooses one template, keeping its editor beside the list, when a row is tapped wide.
    onSelectTemplate: (TemplateKind) -> Unit,
    // The player's own volume in percent.
    appVolumePercent: Int,
    // Plays at another volume while the slider moves.
    onAppVolumeChange: (Int) -> Unit,
    // Saves the volume once the slider rests.
    onAppVolumeCommit: () -> Unit,
    // The chosen memory limit and the device memory that bounds it.
    trackLevelMemoryLimit: TrackLevelMemoryLimit,
    deviceMemoryMb: Int,
    // True when no keyring answers, so the broken-keystore line shows.
    showNoKeystoreNotice: Boolean,
    // The open folder's read-only line, or null when the folder can be written.
    readOnlyFolderNotice: ReadOnlyFolderNotice?,
    // Hands the read-only folder line's help address to the system.
    onLearnMoreReadOnlyFolder: (String) -> Unit,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
) {
    CompositionTestHook.record("wholeWindowSettings")
    // What:     `density`, `touchSlopPx`, `direction`, `inputModes` read the device answers the shared list asks for.
    // Why:      The end zone, drag slop, mirrored keys, larger-text wrap, Tab rows and focus ring follow the device,
    //           as they did on the hand-written Settings page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const density = useDensity(); const touchSlop = useViewConfiguration().touchSlop; ...
    // ```
    /** Device density and system text scale of this window. */
    val density = LocalDensity.current
    /** Touch slop of this device, in physical pixels. */
    val touchSlopPx: Float = LocalViewConfiguration.current.touchSlop
    /** Reading direction of this window. */
    val direction = LocalLayoutDirection.current
    /** The last input mode, which decides whether the focus ring shows. */
    val inputModes = LocalInputModeManager.current
    /** Width in dp of each end of the Volume track that counts as 0% or 100%. */
    val volumeEndZone: Float = APP_VOLUME_FINGER_ZONE_DP + touchSlopPx / density.density
    /** Distance in dp a finger moves sideways before a Volume drag starts, so a vertical scroll leaves it alone. */
    val volumeDragSlop: Float = touchSlopPx / density.density
    /** True when the system text size is larger than 100 percent, so rows wrap. */
    val enlargedText: Boolean = density.fontScale > 1f
    /** True when the reading direction is right to left. */
    val rightToLeft: Boolean = direction == LayoutDirection.Rtl
    /** True while the last input mode is a keyboard, so the generated ring and scroll bar follow it. */
    val keyboardInUse: Boolean = inputModes.inputMode == InputMode.Keyboard
    /** Whether the player currently inverts the system appearance. */
    val inversion = LocalThemeInversion.current
    handToWindow("settings") {
        window.state.settingsBackSpokenName.setIfChanged(SETTINGS_BACK_SPOKEN_NAME)
        window.state.permissionsRowSupporting.setIfChanged(PERMISSIONS_ROW_SUPPORTING_TEXT)
        window.state.licensesRowSupporting.setIfChanged(LICENSES_ROW_SUPPORTING_TEXT)
        window.state.settingsRows.setIfChanged(slintSettingsRowsOf(templateLines))
        window.state.settingsSelected.setIfChanged(TemplateKind.entries.indexOf(selectedTemplate))
        window.state.autoPlayOnSelect.setIfChanged(autoPlayOnSelect)
        window.state.autoPlayOnSelectText.setIfChanged(autoPlayOnSelectSupportingText(enabled = autoPlayOnSelect))
        window.state.appVolumePercent.setIfChanged(appVolumePercent)
        window.state.appVolumeText.setIfChanged(appVolumePercentText(percent = appVolumePercent))
        window.state.settingsVolumeSpoken.setIfChanged(appVolumePercentText(percent = appVolumePercent))
        window.state.settingsVolumeLeftEnd.setIfChanged(volumeEndZone)
        window.state.settingsVolumeRightEnd.setIfChanged(volumeEndZone)
        window.state.settingsVolumeArrowStep.setIfChanged(SETTINGS_VOLUME_ARROW_STEP)
        window.state.settingsVolumeStep.setIfChanged(SETTINGS_VOLUME_STEP)
        window.state.settingsVolumeDragSlop.setIfChanged(volumeDragSlop)
        window.state.settingsRightToLeft.setIfChanged(rightToLeft)
        window.state.settingsEnlargedText.setIfChanged(enlargedText)
        window.state.settingsTabMovesRows.setIfChanged(true)
        window.state.settingsAnnounceSelected.setIfChanged(settingsIsWide)
        window.state.memorySummary.setIfChanged(
            trackLevelMemorySupportingLine(limit = trackLevelMemoryLimit, deviceMemoryMb = deviceMemoryMb),
        )
        window.state.keystoreNotice.setIfChanged(
            if (showNoKeystoreNotice) KEYSTORE_NOTICE_NO_KEYSTORE_TEXT else "",
        )
        window.state.folderWriteNoticeSettingsLine.setIfChanged(readOnlyFolderNotice?.title.orEmpty())
        window.state.folderWriteNoticeHelpUrl.setIfChanged(readOnlyFolderNotice?.helpPageUrl.orEmpty())
        if (Focus.ringVisible.value != keyboardInUse) Focus.ringVisible.value = keyboardInUse
        window.state.settingsToggleAutoPlay.f = { onToggleAutoPlay() }
        window.state.settingsInvertChanged.f = { enabled -> if (enabled != inversion.enabled) inversion.toggle() }
        window.state.settingsOpenTemplate.f = { index ->
            TemplateKind.entries.getOrNull(index)?.let(onOpenTemplate)
        }
        window.state.settingsSelectTemplate.f = { index ->
            TemplateKind.entries.getOrNull(index)?.let(onSelectTemplate)
        }
        window.state.folderWriteNoticeLearnMore.f = { url -> onLearnMoreReadOnlyFolder(url) }
        window.state.settingsVolumeChanged.f = { percent -> onAppVolumeChange(percent) }
        window.state.settingsVolumeCommitted.f = { _ -> onAppVolumeCommit() }
        window.state.settingsOpenTextSize.f = {
            window.state.settingsStartOnTextSize.setIfChanged(false)
            onGo(PlayerRoute.TextSize)
        }
        window.state.settingsOpenMemory.f = {
            window.state.settingsStartOnMemory.setIfChanged(false)
            onGo(PlayerRoute.Memory)
        }
        window.state.settingsOpenPermissions.f = {
            window.state.settingsStartOnPermissions.setIfChanged(false)
            onGo(PlayerRoute.Permissions)
        }
        window.state.settingsOpenLicenses.f = {
            window.state.settingsStartOnLicenses.setIfChanged(false)
            onGo(PlayerRoute.Licenses)
        }
    }
}
