// Draws the generated FolderPickerPane for the conformance bench with invented content, on the window's canvas.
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

// What: `FolderPickerPaneExample` draws the generated FolderPickerPane with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same FolderPickerPane content.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FolderPickerPaneExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun FolderPickerPaneExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    val screenState = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        FolderPickerPaneState().apply {
        cells.set(listOf(
            S_FolderRailCell(key = "A", label = "A", sectionStart = false),
            S_FolderRailCell(key = "L", label = "L", sectionStart = false),
            S_FolderRailCell(key = "M", label = "M", sectionStart = false),
            S_FolderRailCell(key = "Q", label = "Q", sectionStart = false),
        ))
        currentFolder.set("Lantern Harbour")
        currentCell.set("L")
        active.set(true)
        reducedMotion.set(false)
        PickerLayout.sample.set(listOf(
            S_FolderName(name = "", sectionStart = true, heading = "A", x = 0f, y = 0f, width = 349f, height = 38f, shift = 0f, place = 0),
            S_FolderName(name = "", sectionStart = true, heading = "L", x = 0f, y = 38f, width = 349f, height = 54f, shift = 0f, place = 0),
            S_FolderName(name = "Lantern Harbour", sectionStart = false, heading = "L", x = 0f, y = 92f, width = 143f, height = 48f, shift = 0f, place = 0),
            S_FolderName(name = "Moss at Dusk", sectionStart = false, heading = "L", x = 151f, y = 92f, width = 107f, height = 48f, shift = 0f, place = 1),
            S_FolderName(name = "", sectionStart = true, heading = "M", x = 0f, y = 140f, width = 349f, height = 54f, shift = 0f, place = 1),
            S_FolderName(name = "Quiet Engine", sectionStart = false, heading = "M", x = 0f, y = 194f, width = 96f, height = 48f, shift = 0f, place = 2),
            S_FolderName(name = "Paper Lantern", sectionStart = false, heading = "P", x = 104f, y = 194f, width = 118f, height = 48f, shift = 0f, place = 3),
        ))
        PickerLayout.sampleHeight.set(242f)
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
                FolderPickerPane(screenState)
            }
        }
    }
}
