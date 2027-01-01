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
import androidx.compose.ui.unit.dp
import dev.monochromatic.conformance.benchRobotoFlex
import dev.monochromatic.conformance.benchTextTable
import examples.player.support.LocalSlintFontHost
import examples.player.support.SlintTextScaleArea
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
    val screenState = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        SettingsPageState().apply {
        rows.set(listOf(
            S_SettingsTemplateRow(label = "Track rows", line = "3:20 −1.0 dBTP", icon = "queue_music"),
            S_SettingsTemplateRow(label = "Playing track", line = "1 of 4 −1.0 dBTP", icon = "play_circle"),
        ))
        autoPlayEnabled.set(false)
        autoPlayText.set("Select first, then Play")
        textSizeSummary.set("20, 20, 14, 14")
        textSizeSpoken.set("Pane titles 20, group heading letters 20, folder names 14, track titles 14")
        memorySummary.set("Automatic")
        appVolumePercent.set(80)
        volumeText.set("80%")
        }
    }
    // The player's sizes take the bench's Sp table, matching Slint, and draw with font scale one so no letter grows twice.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        SlintTextScaleArea(
            density = density,
            table = benchTextTable(textScale),
            applyTable = { table -> Sp.to.value = table },
        ) {
            Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
                SettingsPage(screenState)
            }
        }
    }
}
