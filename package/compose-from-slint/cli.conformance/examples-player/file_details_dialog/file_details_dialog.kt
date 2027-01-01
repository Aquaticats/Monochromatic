// Draws the generated FileDetailsDialog for the conformance bench with invented content, on the window's canvas.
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

// What: `FileDetailsDialogExample` draws the generated FileDetailsDialog with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same FileDetailsDialog content.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FileDetailsDialogExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun FileDetailsDialogExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    val screenState = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        FileDetailsDialogState().apply {
        details.set(S_FileDetails(name = "Bright Tide.flac", folder = "Lantern Harbour", reading = false, tall = false))
        facts.set(listOf(
            S_FileFact(kind = 0, heading = "File", cells = emptyList(), label = "", value = "", labelWidth = 0f),
            S_FileFact(kind = 3, heading = "", cells = emptyList(), label = "", value = "Bright Tide.flac", labelWidth = 0f),
            S_FileFact(kind = 4, heading = "", cells = emptyList(), label = "", value = "Lantern Harbour", labelWidth = 0f),
            S_FileFact(kind = 5, heading = "", cells = emptyList(), label = "", value = "", labelWidth = 0f),
            S_FileFact(kind = 0, heading = "Audio", cells = emptyList(), label = "", value = "", labelWidth = 0f),
            S_FileFact(kind = 1, heading = "", cells = listOf(S_FactCell(label = "Duration", value = "3:35"), S_FactCell(label = "True peak", value = "−1.0 dBTP")), label = "", value = "", labelWidth = 0f),
            S_FileFact(kind = 2, heading = "", cells = emptyList(), label = "Codec", value = "FLAC", labelWidth = 120f),
        ))
        cellWidth.set(160f)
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
                FileDetailsDialog(screenState)
            }
        }
    }
}
