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
import androidx.compose.runtime.SideEffect
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.autoPlayOnSelectSupportingText
import dev.monochromatic.musicplayer.generated.S_SettingsTemplateRow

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

// What:     `fun wholeWindowSettings(window, templateLines, autoPlayOnSelect, ...)` hands the values of the Settings list over and takes its changes.
// Why:      The host saves them and acts on them.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowSettings(window, templateLines, autoPlayOnSelect, ...): void { useEffect(() => { /* write each property that differs */ }); }
// ```
/** Hands the Settings list's values to [window] and sends its changes to the host. */
@Composable
internal fun wholeWindowSettings(
    // The generated window.
    window: WholeWindow,
    // What each template writes for an example song.
    templateLines: Map<TemplateKind, String>,
    // Whether choosing a song starts it.
    autoPlayOnSelect: Boolean,
    // Switches that.
    onToggleAutoPlay: () -> Unit,
    // The player's own volume in percent.
    appVolumePercent: Int,
    // Plays at another volume while the slider moves.
    onAppVolumeChange: (Int) -> Unit,
    // Saves the volume once the slider rests.
    onAppVolumeCommit: () -> Unit,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
) {
    SideEffect {
        window.state.settingsRows.setIfChanged(slintSettingsRowsOf(templateLines))
        window.state.autoPlayOnSelect.setIfChanged(autoPlayOnSelect)
        window.state.autoPlayOnSelectText.setIfChanged(autoPlayOnSelectSupportingText(enabled = autoPlayOnSelect))
        window.state.appVolumePercent.setIfChanged(appVolumePercent)
        window.state.appVolumeText.setIfChanged("$appVolumePercent%")
        window.state.settingsToggleAutoPlay.f = { onToggleAutoPlay() }
        window.state.settingsVolumeChanged.f = { percent -> onAppVolumeChange(percent) }
        window.state.settingsVolumeCommitted.f = { _ -> onAppVolumeCommit() }
        window.state.settingsOpenTextSize.f = { onGo(PlayerRoute.TextSize) }
        window.state.settingsOpenMemory.f = { onGo(PlayerRoute.Memory) }
        window.state.settingsOpenPermissions.f = { onGo(PlayerRoute.Permissions) }
        window.state.settingsOpenLicenses.f = { onGo(PlayerRoute.Licenses) }
    }
}
