// Draws the generated SettingsPage for the conformance bench with invented content, on the window's canvas.
package examples.player

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import dev.monochromatic.conformance.benchRobotoFlex
import examples.player.support.LocalSlintFontHost
import examples.player.support.SlintFontHost

// What: `SettingsPageExample` draws the generated SettingsPage with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same SettingsPage content.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SettingsPageExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun SettingsPageExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    val state = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        SettingsPageState().apply {
        state.rows.set(listOf(
            S_SettingsTemplateRow(label = "Track rows", line = "3:20 −1.0 dBTP", icon = "queue_music"),
            S_SettingsTemplateRow(label = "Playing track", line = "1 of 4 −1.0 dBTP", icon = "play_circle"),
        ))
        state.autoPlayEnabled.set(false)
        state.autoPlayText.set("Select first, then Play")
        state.textSizeSummary.set("20, 20, 14, 14")
        state.textSizeSpoken.set("Pane titles 20, group heading letters 20, folder names 14, track titles 14")
        state.memorySummary.set("Automatic")
        state.appVolumePercent.set(80)
        state.volumeText.set("80%")
        }
    }
    // The player's sizes already follow the bench scale, so sp stays unscaled.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalDensity provides Density(density.density, 1f),
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
            SettingsPage(state)
        }
    }
}
