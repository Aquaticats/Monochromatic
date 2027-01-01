// Draws the generated AppWindow for the conformance bench with invented content, on the window's canvas.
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
import examples.player.support.SlintMotionHost
import examples.player.support.SlintFontHost

// What: `AppWindowExample` draws the generated AppWindow with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same AppWindow content.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function AppWindowExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun AppWindowExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    // The player's sizes pass through sp under the bench font scale, matching the Sp table Slint uses.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalDensity provides Density(density.density, textScale),
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        SlintMotionHost {
        val screenState = remember(dark, rtl, textScale) {
            Theme.schemeOverride.set(if (dark) 2 else 1)
            AppWindowState().apply {
            folderTitle.set("Lantern Harbour")
            foldedTitle.set("Lantern Harbour")
            libraryName.set("Folders")
            currentFolder.set("Lantern Harbour")
            currentCell.set("L")
            railCells.set(listOf(
                S_FolderRailCell(key = "A", label = "A", sectionStart = false),
                S_FolderRailCell(key = "L", label = "L", sectionStart = false),
                S_FolderRailCell(key = "M", label = "M", sectionStart = false),
                S_FolderRailCell(key = "Q", label = "Q", sectionStart = false),
            ))
            trackRows.set(listOf(
                S_TrackListRow(kind = 0, title = "Bright Tide", supporting = "3:35 · −1.0 dBTP", current = true, index = 0, titleWrapped = false, titleCut = false, supportingCut = false),
                S_TrackListRow(kind = 0, title = "Moss at Dusk", supporting = "4:12 · −0.7 dBTP", current = false, index = 1, titleWrapped = false, titleCut = false, supportingCut = false),
                S_TrackListRow(kind = 1, title = "Quiet Engine", supporting = "2 tracks", current = false, index = -1, titleWrapped = false, titleCut = false, supportingCut = false),
                S_TrackListRow(kind = 0, title = "Paper Lantern", supporting = "2:48 · −1.3 dBTP", current = false, index = 2, titleWrapped = false, titleCut = false, supportingCut = false),
            ))
            deckTitle.set("Bright Tide")
            deckFolder.set("Lantern Harbour")
            deckSubtitle.set("1 of 3")
            shuffleFolderLabel.set("Lantern Harbour")
            position.set(60f)
            duration.set(215f)
            positionText.set("1:00")
            durationText.set("3:35")
            playing.set(true)
            playbackMode.set(1)
            currentIndex.set(0)
            trackName.set("Lantern Harbour/Bright Tide.flac")
            libraryAvailable.set(true)
            firstRunState.set(0)
            route.set(0)
            }
        }
        Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
            AppWindow(screenState)
        }
        }
    }
}
