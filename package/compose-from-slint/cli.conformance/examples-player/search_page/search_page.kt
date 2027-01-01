// Draws the generated SearchPage for the conformance bench with invented content, on the window's canvas.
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

// What: `SearchPageExample` draws the generated SearchPage with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same SearchPage content.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SearchPageExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun SearchPageExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    val screenState = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        SearchPageState().apply {
        rows.set(listOf(
            S_SearchRow(
                kind = 0,
                titleFirst = listOf(S_SearchSegment(text = "Lan", emphasized = true), S_SearchSegment(text = "tern Harbour", emphasized = false)),
                titleSecond = emptyList(),
                titleCut = false,
                titleFull = "Lantern Harbour",
                parentFirst = emptyList(),
                parentSecond = emptyList(),
                parentCut = false,
                parentFull = "",
                hasParent = false,
                current = false,
                playing = false,
                spoken = "Lantern Harbour, Folder",
                index = 0,
            ),
            S_SearchRow(
                kind = 1,
                titleFirst = listOf(S_SearchSegment(text = "Bright Tide", emphasized = false)),
                titleSecond = emptyList(),
                titleCut = false,
                titleFull = "Bright Tide",
                parentFirst = listOf(S_SearchSegment(text = "Lan", emphasized = true), S_SearchSegment(text = "tern Harbour", emphasized = false)),
                parentSecond = emptyList(),
                parentCut = false,
                parentFull = "Lantern Harbour",
                hasParent = true,
                current = true,
                playing = true,
                spoken = "Bright Tide, Track, Lantern Harbour",
                index = 0,
            ),
            S_SearchRow(
                kind = 1,
                titleFirst = listOf(S_SearchSegment(text = "Paper Lan", emphasized = true), S_SearchSegment(text = "tern", emphasized = false)),
                titleSecond = emptyList(),
                titleCut = false,
                titleFull = "Paper Lantern",
                parentFirst = listOf(S_SearchSegment(text = "Lan", emphasized = true), S_SearchSegment(text = "tern Harbour", emphasized = false)),
                parentSecond = emptyList(),
                parentCut = false,
                parentFull = "Lantern Harbour",
                hasParent = true,
                current = false,
                playing = false,
                spoken = "Paper Lantern, Track, Lantern Harbour",
                index = 2,
            ),
        ))
        query.set("lan")
        compact.set(true)
        contentStartX.set(16f)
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
                SearchPage(screenState)
            }
        }
    }
}
