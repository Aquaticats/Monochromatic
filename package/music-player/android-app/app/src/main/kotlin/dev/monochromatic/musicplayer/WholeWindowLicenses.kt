// What:     `package dev.monochromatic.musicplayer` places the window's Licenses page beside the host that calls it.
// Why:      The generated page lists the notice blocks; this part reads the notices when the page opens.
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
// import { useEffect, useState } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.LICENSES_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.LICENSES_FAILED_TEXT
import dev.monochromatic.musicplayer.core.LICENSES_LOADING_TEXT
import dev.monochromatic.musicplayer.generated.S_LicenseBlock

// What:     `internal val DESTINATION_SIDE_INSET: Dp = 16.dp` is the inset between a detail page edge and its text.
// Why:      The Licenses page and the template page stand at the same edge.
//
// In TS you'd write (pseudocode):
// ```ts
// const DESTINATION_SIDE_INSET = 16;
// ```
/** Inset in dp between a detail page's edge and its text. */
internal val DESTINATION_SIDE_INSET: Dp = 16.dp

// What:     `internal fun closeWideSettingsFromSubPage(window, onGo)` clears the subpages' return-focus flags and the
//           held notice blocks, then leaves Settings for the player.
// Why:      A wide window keeps its list mounted, so nothing else clears them; a later opening starts on its first
//           row unless a page's Back asks otherwise, as the desktop's close does.
//
// In TS you'd write (pseudocode):
// ```ts
// function closeWideSettingsFromSubPage(window, onGo) {
//   window.settingsStartOnTextSize = false; window.settingsStartOnMemory = false;
//   window.settingsStartOnPermissions = false; window.settingsStartOnLicenses = false;
//   window.licensesBlocks = [];
//   onGo("player");
// }
// ```
/** Clears the return-focus flags a subpage's Back set and leaves wide Settings for the player. */
internal fun closeWideSettingsFromSubPage(
    // The generated window.
    window: WholeWindow,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
) {
    window.state.settingsStartOnTextSize.setIfChanged(false)
    window.state.settingsStartOnMemory.setIfChanged(false)
    window.state.settingsStartOnPermissions.setIfChanged(false)
    window.state.settingsStartOnLicenses.setIfChanged(false)
    window.state.licensesBlocks.setIfChanged(emptyList())
    onGo(PlayerRoute.Player)
}

// What:     `fun wholeWindowLicenses(window, isOpen, settingsIsWide, onGo, readNotices)` reads the notices when the
//           page opens, hands the blocks, loading words and failure words over, and takes Back.
// Why:      The notice text is read off the main thread through the same loader the hand-written page used (D132),
//           and released when the page closes so the window holds no second copy of it.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowLicenses(window, isOpen, settingsIsWide, onGo, readNotices): void {
//   const [load, setLoad] = useState("loading");
//   useEffect(() => { if (isOpen) loadLicenses(readNotices).then(setLoad); }, [isOpen]);
//   useEffect(() => { /* write each property that differs */ });
// }
// ```
/** Hands the Licenses page's blocks and words to [window] over [readNotices], read when the page opens. */
@Composable
internal fun wholeWindowLicenses(
    // The generated window.
    window: WholeWindow,
    // Whether this page is the open one.
    isOpen: Boolean,
    // Whether Settings shows its pages beside its list.
    settingsIsWide: Boolean,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
    // Reads the whole notice text off the main thread.
    readNotices: suspend () -> String,
) {
    CompositionTestHook.record("wholeWindowLicenses")
    /** Latest reader, so a new lambda on recomposition does not restart the load. */
    val reader by rememberUpdatedState(readNotices)
    /** What the page shows now. */
    var load: LicensesLoad by remember { mutableStateOf(LicensesLoad.Loading) }
    LaunchedEffect(isOpen) {
        if (isOpen) {
            load = loadLicenses(readNotices = { reader() })
        }
    }
    /** What the page shows, read here and not in the block: only a read out here draws again when the texts arrive. */
    val shown: LicensesLoad = load
    handToWindow("licenses") {
        window.state.pageBackSpokenName.setIfChanged(LICENSES_BACK_DESCRIPTION)
        // Android holds no Slint, so the "Made with Slint" mark and its band are left out (D213).
        window.state.licensesShowsAboutSlint.setIfChanged(false)
        window.state.licensesTextInset.setIfChanged(DESTINATION_SIDE_INSET.value)
        window.state.licensesLoadingText.setIfChanged(
            if (shown is LicensesLoad.Loading) LICENSES_LOADING_TEXT else "",
        )
        window.state.licensesFailureText.setIfChanged(
            if (shown is LicensesLoad.Failed) LICENSES_FAILED_TEXT else "",
        )
        /** Blocks to hand over: the loaded ones while open, none otherwise so the text is released on leaving. */
        val blocks: List<S_LicenseBlock> = if (isOpen && shown is LicensesLoad.Loaded) {
            shown.blocks
        } else {
            emptyList()
        }
        window.state.licensesBlocks.setIfChanged(blocks)
        window.state.licensesBack.f = {
            if (settingsIsWide) {
                closeWideSettingsFromSubPage(window = window, onGo = onGo)
            } else {
                window.state.settingsStartOnLicenses.setIfChanged(true)
                onGo(PlayerRoute.Settings)
            }
        }
    }
}
