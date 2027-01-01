// Draws the generated TemplateEditor for the conformance bench with invented content, on the window's canvas.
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

// What: `TemplateEditorExample` draws the generated TemplateEditor with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same TemplateEditor content.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TemplateEditorExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun TemplateEditorExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    val state = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        TemplateEditorState().apply {
        state.title.set("Track rows")
        state.text.set("$tf(mi(len), m:ss)$ $mi(peak)$")
        state.previewRows.set(listOf(
            S_EditorPreviewRow(title = "Bright Tide", supporting = "3:35 −1.0 dBTP"),
            S_EditorPreviewRow(title = "Paper Lantern", supporting = "2:48 −1.3 dBTP"),
        ))
        state.notes.set(listOf("From your library."))
        state.fields.set(listOf(
            S_EditorFieldRow(label = "Title", insert = "mi(title)", value = "Bright Tide"),
            S_EditorFieldRow(label = "File name", insert = "mi(file)", value = "Bright Tide.flac"),
            S_EditorFieldRow(label = "Extension", insert = "mi(ext)", value = "flac"),
            S_EditorFieldRow(label = "Folder", insert = "mi(folder)", value = "Lantern Harbour"),
            S_EditorFieldRow(label = "Path", insert = "mi(path)", value = "Lantern Harbour/Bright Tide.flac"),
            S_EditorFieldRow(label = "Duration", insert = "mi(len)", value = "215"),
            S_EditorFieldRow(label = "True peak", insert = "mi(peak)", value = "−1.0 dBTP"),
        ))
        state.canReset.set(false)
        }
    }
    // The player's sizes already follow the bench scale, so sp stays unscaled.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalDensity provides Density(density.density, 1f),
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
            TemplateEditor(state)
        }
    }
}
