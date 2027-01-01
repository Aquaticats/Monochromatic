// Draws the generated TrackMenu for the conformance bench with invented content, on the window's canvas.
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

// What: `TrackMenuExample` draws the generated TrackMenu with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same TrackMenu content.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TrackMenuExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun TrackMenuExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    val screenState = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        TrackMenuState().apply {
        title.set("Bright Tide")
        startInset.set(0f)
        items.set(listOf(
            S_TrackMenuItem(label = "Play", labelBefore = "", access = "P", labelAfter = "lay", icon = 0, destructive = false, dividerBefore = false, value = "", shortcut = "Enter"),
            S_TrackMenuItem(label = "Start shuffle from here", labelBefore = "", access = "S", labelAfter = "tart shuffle from here", icon = 1, destructive = false, dividerBefore = false, value = "", shortcut = ""),
            S_TrackMenuItem(label = "File details", labelBefore = "File ", access = "d", labelAfter = "etails", icon = 2, destructive = false, dividerBefore = true, value = "-1.0 dBTP", shortcut = ""),
            S_TrackMenuItem(label = "Show in file manager", labelBefore = "Show in ", access = "f", labelAfter = "ile manager", icon = 3, destructive = false, dividerBefore = true, value = "", shortcut = "Ctrl+Shift+E"),
            S_TrackMenuItem(label = "Copy filename", labelBefore = "", access = "C", labelAfter = "opy filename", icon = 4, destructive = false, dividerBefore = false, value = "", shortcut = "Ctrl+Shift+C"),
            S_TrackMenuItem(label = "Move to trash", labelBefore = "", access = "M", labelAfter = "ove to trash", icon = 5, destructive = true, dividerBefore = false, value = "", shortcut = "Delete"),
        ))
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
                TrackMenu(screenState)
            }
        }
    }
}
