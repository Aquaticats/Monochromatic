// What:     `package dev.monochromatic.musicplayer` places the window's text sizes beside the host that calls it.
// Why:      The chosen sizes change the Text size page and every list, which read them from one generated global.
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
import dev.monochromatic.musicplayer.core.TEXT_SIZE_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.TextSizeElement
import dev.monochromatic.musicplayer.core.TextSizes
import dev.monochromatic.musicplayer.core.textSizeSpokenSummary
import dev.monochromatic.musicplayer.core.textSizeSummary
import dev.monochromatic.musicplayer.generated.TextSize

// What:     `fun wholeWindowTextSizes(window, sizes, onSizesChange, settingsIsWide, onGo)` hands the chosen text sizes
//           over and takes each change.
// Why:      The host saves them, and wide Settings returns to the player while a narrow page returns to the list.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowTextSizes(window, sizes, onSizesChange, settingsIsWide, onGo): void {
//   useEffect(() => { /* write each property that differs */ });
// }
// ```
/** Hands [sizes] to [window] and sends the Text size page's changes to the host. */
@Composable
internal fun wholeWindowTextSizes(
    // The generated window.
    window: WholeWindow,
    // The sizes the listener chose.
    sizes: TextSizes,
    // Saves other sizes.
    onSizesChange: (TextSizes) -> Unit,
    // Whether Settings shows its pages beside its list.
    settingsIsWide: Boolean,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
) {
    CompositionTestHook.record("wholeWindowTextSizes")
    handToWindow("textSizes") {
        window.state.pageBackSpokenName.setIfChanged(TEXT_SIZE_BACK_DESCRIPTION)
        window.state.textSizeSummary.setIfChanged(textSizeSummary(sizes))
        window.state.textSizeSpoken.setIfChanged(textSizeSpokenSummary(sizes))
        window.state.textSizesDefault.setIfChanged(sizes.isDefault())
        TextSize.paneTitle.setIfChanged(sizes.paneTitleSp.toFloat())
        TextSize.groupHeading.setIfChanged(sizes.groupHeadingSp.toFloat())
        TextSize.folderName.setIfChanged(sizes.folderNameSp.toFloat())
        TextSize.trackTitle.setIfChanged(sizes.trackTitleSp.toFloat())
        window.state.settingsStepTextSize.f = { index, step ->
            TextSizeElement.fromIndex(index)?.let { element -> onSizesChange(sizes.stepped(element, step)) }
        }
        window.state.settingsSetTextSize.f = { index, value ->
            TextSizeElement.fromIndex(index)?.let { element -> onSizesChange(sizes.with(element, value)) }
        }
        window.state.settingsResetTextSizes.f = { onSizesChange(TextSizes.Default) }
        window.state.textSizeBack.f = {
            if (settingsIsWide) {
                closeWideSettingsFromSubPage(window = window, onGo = onGo)
            } else {
                window.state.settingsStartOnTextSize.setIfChanged(true)
                onGo(PlayerRoute.Settings)
            }
        }
    }
}
