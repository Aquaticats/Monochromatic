// Draws the generated DeckAsAButton for the conformance bench with invented content, on the window's canvas.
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

// What: `DeckAsAButtonExample` draws the generated DeckAsAButton with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same DeckAsAButton content.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DeckAsAButtonExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun DeckAsAButtonExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    val screenState = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        DeckAsAButtonState().apply {
        open.set(false)
        reducedMotion.set(true)
        deckWidth.set(411f)
        keptAbove.set(58f)
        album.set("Lantern Harbour")
        track.set("Bright Tide")
        status.set(E_DeckStatus.Playing)
        mode.set(1)
        }
    }
    // The player's sizes already follow the bench scale, so sp stays unscaled.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalDensity provides Density(density.density, 1f),
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
            DeckAsAButton(screenState)
        }
    }
}
