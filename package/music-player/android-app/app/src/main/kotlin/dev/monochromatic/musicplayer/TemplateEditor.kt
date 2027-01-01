// The Android side of the template editor page: draws the generated TemplateEditor from the desktop's
// template_editor.slint over the shared editor state, keeps the template text and selection in step with it, and wraps
// the page in the frame that keeps the system bars and the keyboard clear.

// What:     `package dev.monochromatic.musicplayer` places this wrapper beside the other Android screen wrappers.
// Why:      the generated page lives in `.generated` and this file applies the app's theme, insets, fold and state.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.background` fills behind the generated screen with the player canvas.
// Why:      the status-bar strip above the generated page takes the same canvas color.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from "compose/foundation";
// ```
import androidx.compose.foundation.background

// What:     `import androidx.compose.foundation.layout.Box`, `Column`, `WindowInsets`, `windowInsetsPadding`,
//           `windowInsetsTopHeight`, `fillMaxSize`, `fillMaxWidth` and `imePadding` build the Android frame.
// Why:      the page starts below the status bar, stays clear of the navigation bar and shrinks above the keyboard.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, Column, WindowInsets, fillMaxSize, fillMaxWidth, imePadding, windowInsetsPadding } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.windowInsetsTopHeight

// What:     `import androidx.compose.runtime.Composable` marks the wrapper composable.
// Why:      the host calls it from a composition.
//
// In TS you'd write (pseudocode):
// ```ts
// // a React component
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.SideEffect` runs a block after composition commits.
// Why:      the page's properties and callbacks are copied after composition, never while it runs.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(fn)
// ```
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.remember` keeps the generated page state across redraws.
// Why:      the field's text, caret, selection and undo state survive a fold change and a text-size change.
//
// In TS you'd write (pseudocode):
// ```ts
// const page = useMemo(() => new TemplateEditorState(), []);
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.ui.platform.LocalLayoutDirection` reads the device reading order.
// Why:      the field label patch stands at the reading start edge, which is the right edge in right-to-left.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useLayoutDirection } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import androidx.compose.ui.Modifier` carries the caller's padding and fill.
// Why:      the wide Settings pane gives the page its start inset through the modifier or startInset.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.unit.Dp` and `dp` type the start inset in density-independent pixels.
// Why:      the pane clearance reaches this wrapper in dp and becomes Slint logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Dp, dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.core.CreaseState` carries the window's fold report.
// Why:      the generated page reads the same Fold global the other generated screens read.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CreaseState } from "./core/CreaseReading";
// ```
import dev.monochromatic.musicplayer.core.CreaseState

// What:     `import dev.monochromatic.musicplayer.core.TemplateEditorEdit` names one edit the field reports.
// Why:      the field's byte offsets are converted to the character offsets the shared state expects.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TemplateEditorEdit } from "./core/TemplateEditorState";
// ```
import dev.monochromatic.musicplayer.core.TEMPLATE_EDITOR_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.TemplateEditorEdit

// What:     `import dev.monochromatic.musicplayer.core.TemplateEditorState` names the shared editor state.
// Why:      the wrapper draws this state and reports every edit back into it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TemplateEditorState } from "./core/TemplateEditorState";
// ```
import dev.monochromatic.musicplayer.core.TemplateEditorFieldEntry
import dev.monochromatic.musicplayer.core.TemplateEditorState

// What:     `import dev.monochromatic.musicplayer.core.TemplateHelp` names the help around the caret.
// Why:      the page shows its signature and sentence under the template field.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TemplateHelp } from "./core/TemplateEditorState";
// ```
import dev.monochromatic.musicplayer.core.TemplateHelp
import dev.monochromatic.musicplayer.core.TemplatePreviewRow

// What:     `import dev.monochromatic.musicplayer.generated.S_EditorFieldRow` is one insertable field row record.
// Why:      the generated page reads its fields from this record.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { S_EditorFieldRow } from "./generated/S_EditorFieldRow";
// ```
import dev.monochromatic.musicplayer.generated.S_EditorFieldRow

// What:     `import dev.monochromatic.musicplayer.generated.S_EditorHelpSegment` is one help signature piece.
// Why:      the generated page draws the argument around the caret at grade 150 from these pieces.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { S_EditorHelpSegment } from "./generated/S_EditorHelpSegment";
// ```
import dev.monochromatic.musicplayer.generated.S_EditorHelpSegment

// What:     `import dev.monochromatic.musicplayer.generated.S_EditorPreviewRow` is one preview row record.
// Why:      the generated page reads its preview rows from this record.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { S_EditorPreviewRow } from "./generated/S_EditorPreviewRow";
// ```
import dev.monochromatic.musicplayer.generated.S_EditorPreviewRow

// What:     `import dev.monochromatic.musicplayer.generated.TemplateEditor` is the generated page composable.
// Why:      the Android app draws the shared page from the desktop's `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TemplateEditor } from "./generated/TemplateEditor";
// ```
import dev.monochromatic.musicplayer.generated.TemplateEditor

// What:     `import dev.monochromatic.musicplayer.generated.TemplateEditorState as GeneratedTemplateEditorState`
//           names the generated page's property and callback record.
// Why:      the Android wrapper sets each drawn value and callback on it after composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TemplateEditorState as GeneratedTemplateEditorState } from "./generated/TemplateEditor";
// ```
import dev.monochromatic.musicplayer.generated.TemplateEditorState as GeneratedTemplateEditorState

// What:     `import dev.monochromatic.musicplayer.generated.support.utf16IndexToUtf8ByteOffset` and
//           `utf8ByteOffsetToUtf16Index` convert between Kotlin character offsets and Slint byte offsets.
// Why:      the shared state counts characters while the Slint field reports and accepts UTF-8 byte offsets.
//
// In TS you'd write (pseudocode):
// ```ts
// import { utf16IndexToUtf8ByteOffset, utf8ByteOffsetToUtf16Index } from "./generated/support/SlintTextInput";
// ```
import dev.monochromatic.musicplayer.generated.support.utf16IndexToUtf8ByteOffset
import dev.monochromatic.musicplayer.generated.support.utf8ByteOffsetToUtf16Index

// What:     `data class TemplateEditorActions(...)` holds the callbacks the editor reports to its host.
// Why:      the host applies each report to its state, so the page stays a drawing of the open editor state.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateEditorActions = { onEdit(edit): void; onFocusChanged(focused): void; onInsertField(mode): void;
//   onReset(): void; onBack(): void };
// ```
/** Callbacks the template editor reports to the host that owns the state. */
data class TemplateEditorActions(
    /** Reports one edit of the template field with its text and selection. */
    val onEdit: (TemplateEditorEdit) -> Unit,
    /** Reports whether the template field gained or lost keyboard focus. */
    val onFocusChanged: (Boolean) -> Unit,
    /** Reports the mode word of the field tapped in the field list. */
    val onInsertField: (String) -> Unit,
    /** Reports a tap on the way back to the default text. */
    val onReset: () -> Unit,
    /** Reports a tap on the Back target that returns to Settings. */
    val onBack: () -> Unit,
)

// What:     `private fun fieldRowsOf(fields)` turns the state's field list into the generated page's records.
// Why:      the generated screen's field rows take the label, insert call and value in one record each.
//
// In TS you'd write (pseudocode):
// ```ts
// function fieldRowsOf(fields: TemplateEditorFieldEntry[]): S_EditorFieldRow[] {
//   return fields.map(field => ({ label: field.label, insert: field.insert, value: field.value }));
// }
// ```
/** Returns the generated field-row records for the editor state's insertable fields. */
private fun fieldRowsOf(fields: List<TemplateEditorFieldEntry>): List<S_EditorFieldRow> =
    fields.map { field ->
        S_EditorFieldRow(label = field.label, insert = field.insert, value = field.value)
    }

// What:     `private fun helpSignatureSegmentsOf(help)` splits the help signature around the argument the caret is in.
// Why:      the page draws the argument heavier by grade without changing any letter's width (D213).
//
// In TS you'd write (pseudocode):
// ```ts
// function helpSignatureSegmentsOf(help: TemplateHelp | null): S_EditorHelpSegment[] {
//   if (help === null || help.signature === '' || help.parameter === '') return [];
//   const start = help.signature.indexOf(help.parameter);
//   if (start < 0) return [{ text: help.signature, emphasized: false }];
//   const end = start + help.parameter.length;
//   return [
//     ...(start > 0 ? [{ text: help.signature.slice(0, start), emphasized: false }] : []),
//     { text: help.parameter, emphasized: true },
//     ...(end < help.signature.length ? [{ text: help.signature.slice(end), emphasized: false }] : []),
//   ];
// }
// ```
/** Returns the generated help-signature pieces with the argument around the caret marked. */
private fun helpSignatureSegmentsOf(help: TemplateHelp?): List<S_EditorHelpSegment> {
    if (help == null) {
        return emptyList()
    }
    /** Signature of the call around the caret. */
    val signature: String = help.signature
    /** Argument name the caret is in, or empty when there is none. */
    val parameter: String = help.parameter
    if (signature.isEmpty() || parameter.isEmpty()) {
        return emptyList()
    }
    /** Offset just past the argument inside the signature, or -1 when it is not named there. */
    val start: Int = signature.indexOf(parameter)
    if (start < 0) {
        return listOf(S_EditorHelpSegment(text = signature, emphasized = false))
    }
    /** Offset just past the argument inside the signature. */
    val end: Int = start + parameter.length
    /** Pieces in reading order. */
    val segments: MutableList<S_EditorHelpSegment> = mutableListOf()
    if (start > 0) {
        segments.add(S_EditorHelpSegment(text = signature.substring(0, start), emphasized = false))
    }
    segments.add(S_EditorHelpSegment(text = parameter, emphasized = true))
    if (end < signature.length) {
        segments.add(S_EditorHelpSegment(text = signature.substring(end), emphasized = false))
    }
    return segments
}

// What:     `private fun previewRowsOf(rows)` turns the state's preview rows into the generated page's records.
// Why:      the generated screen's preview rows take the title and supporting line in one record each.
//
// In TS you'd write (pseudocode):
// ```ts
// function previewRowsOf(rows: TemplatePreviewRow[]): S_EditorPreviewRow[] {
//   return rows.map(row => ({ title: row.title, supporting: row.supporting }));
// }
// ```
/** Returns the generated preview-row records for the editor state's preview rows. */
private fun previewRowsOf(
    rows: List<TemplatePreviewRow>,
): List<S_EditorPreviewRow> = rows.map { row ->
    S_EditorPreviewRow(title = row.title, supporting = row.supporting)
}

// What:     `@Composable fun templateEditor(...)` draws the generated template editor page for one open template.
// Why:      the page comes from the desktop's Slint file, with Android's insets, immovable draft and selection.
//
// In TS you'd write (pseudocode):
// ```ts
// function templateEditor(props: { state: State; actions: Actions; modifier?: Modifier; embedded?: boolean;
//   startInset?: number; fold?: CreaseState }): UIElement;
// ```
/**
 * Draws the template editor for the open template: header, preview, template field, field list and reset,
 * on the player's canvas color.
 * [embedded] draws it as the right pane of the wide Settings page: its header has no Back target (Back closes
 * Settings) and matches the Settings header's height, and [startInset] moves every text start away from the
 * pane's left edge so text keeps clear of the crease.
 */
@Composable
internal fun templateEditor(
    state: TemplateEditorState,
    actions: TemplateEditorActions,
    modifier: Modifier = Modifier,
    embedded: Boolean = false,
    startInset: Dp = 0.dp,
    fold: CreaseState = rememberCrease(),
) {
    // What:     `title`, `text`, `help` and the lists are read once per composition.
    // Why:      they are the values the generated page draws and they update after the host applies an edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const title = state.kind.label; const text = state.text; const help = state.help;
    // ```
    /** Heading of the page header, which names the open template. */
    val title: String = state.kind.label
    /** The template text as typed, including a draft that does not apply. */
    val text: String = state.text
    /** The typing help for the call around the caret, or null when the caret is outside a call. */
    val help: TemplateHelp? = state.help
    /** The generated page's preview row records. */
    val previewRows: List<S_EditorPreviewRow> = previewRowsOf(state.previewRows)
    /** The generated page's insertable field records. */
    val fields: List<S_EditorFieldRow> = fieldRowsOf(state.fields)
    /** The generated page's help-signature pieces with the current argument marked. */
    val helpSignatureSegments: List<S_EditorHelpSegment> = helpSignatureSegmentsOf(help)
    /** One plain sentence per mistake of the open template. */
    val mistakeLines: List<String> = state.mistakeLines
    /** Plain notes under the preview, naming where the rows come from. */
    val notes: List<String> = state.previewNotes
    /** The note on the reserved line under the notes, empty while the typed template applies. */
    val keptNote: String = state.keptNote
    /** Whether the way back to the default is offered. */
    val canReset: Boolean = state.canReset
    /** Whether the device reading order is right-to-left, so the field label stands at the right edge. */
    val rightToLeft: Boolean = LocalLayoutDirection.current == LayoutDirection.Rtl
    /** The field's selection anchor in UTF-8 bytes, as Slint reports and accepts it. */
    val anchorByte: Int = utf16IndexToUtf8ByteOffset(text, state.selectionStart)
    /** The field's caret in UTF-8 bytes, as Slint reports and accepts it. */
    val cursorByte: Int = utf16IndexToUtf8ByteOffset(text, state.selectionEnd)
    /** The start inset in Slint's logical pixels: the shared page measures from the edge, including its side margin. */
    val startInsetPx: Float = DESTINATION_SIDE_INSET.value + startInset.value
    // What:     `page` is the generated page's state, kept across redraws of this composition.
    // Why:      the field's Compose state keeps its caret, selection and undo stack while the window changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = useMemo(() => new GeneratedTemplateEditorState().apply({ ... }), []);
    // ```
    /** The generated page's state, kept across redraws. */
    val page: GeneratedTemplateEditorState = remember {
        GeneratedTemplateEditorState().apply {
            this.title.value = title
            this.embedded.value = embedded
            this.backSpokenName.value = TEMPLATE_EDITOR_BACK_DESCRIPTION
            this.startInset.value = startInsetPx
            // Android's keyboard leaves template text as typed, without suggestions or auto-capitalisation.
            this.plainKeyboard.value = true
            this.rightToLeft.value = rightToLeft
            this.text.value = text
            this.selectionAnchorByte.value = anchorByte
            this.selectionCursorByte.value = cursorByte
            // Seed the field too, so the first drawn frame already holds the open template and its selection.
            this.fieldInput.text.value = text
            this.fieldInput.field.setSelectionOffsets(anchorByte, cursorByte)
            this.previewRows.value = previewRows
            this.fields.value = fields
            this.mistakeLines.value = mistakeLines
            this.notes.value = notes
            this.keptNote.value = keptNote
            this.canReset.value = canReset
            this.hasHelp.value = help != null
            this.helpSignature.value = help?.signature ?: ""
            this.helpSignatureSegments.value = helpSignatureSegments
            this.helpDescription.value = help?.description ?: ""
            this.back.f = { actions.onBack() }
            this.reset.f = { actions.onReset() }
            this.focusChanged.f = { focused -> actions.onFocusChanged(focused) }
            this.textEdited.f = { editedText, startByte, endByte ->
                actions.onEdit(
                    TemplateEditorEdit(
                        text = editedText,
                        selectionStart = utf8ByteOffsetToUtf16Index(editedText, startByte),
                        selectionEnd = utf8ByteOffsetToUtf16Index(editedText, endByte),
                    ),
                )
            }
            this.insertField.f = { index ->
                state.fields.getOrNull(index)?.let { field -> actions.onInsertField(field.mode) }
            }
        }
    }
    SideEffect {
        // Copy what changed after composition, never while it runs.
        if (page.title.value != title) page.title.value = title
        if (page.embedded.value != embedded) page.embedded.value = embedded
        if (page.backSpokenName.value != TEMPLATE_EDITOR_BACK_DESCRIPTION) {
            page.backSpokenName.value = TEMPLATE_EDITOR_BACK_DESCRIPTION
        }
        if (page.startInset.value != startInsetPx) page.startInset.value = startInsetPx
        if (page.plainKeyboard.value != true) page.plainKeyboard.value = true
        if (page.rightToLeft.value != rightToLeft) page.rightToLeft.value = rightToLeft
        if (page.text.value != text) page.text.value = text
        if (page.selectionAnchorByte.value != anchorByte) page.selectionAnchorByte.value = anchorByte
        if (page.selectionCursorByte.value != cursorByte) page.selectionCursorByte.value = cursorByte
        if (page.previewRows.value != previewRows) page.previewRows.value = previewRows
        if (page.fields.value != fields) page.fields.value = fields
        if (page.mistakeLines.value != mistakeLines) page.mistakeLines.value = mistakeLines
        if (page.notes.value != notes) page.notes.value = notes
        if (page.keptNote.value != keptNote) page.keptNote.value = keptNote
        if (page.canReset.value != canReset) page.canReset.value = canReset
        if (page.hasHelp.value != (help != null)) page.hasHelp.value = help != null
        if (page.helpSignature.value != (help?.signature ?: "")) {
            page.helpSignature.value = help?.signature ?: ""
        }
        if (page.helpSignatureSegments.value != helpSignatureSegments) {
            page.helpSignatureSegments.value = helpSignatureSegments
        }
        if (page.helpDescription.value != (help?.description ?: "")) {
            page.helpDescription.value = help?.description ?: ""
        }
        page.back.f = { actions.onBack() }
        page.reset.f = { actions.onReset() }
        page.focusChanged.f = { focused -> actions.onFocusChanged(focused) }
        page.textEdited.f = { editedText, startByte, endByte ->
            actions.onEdit(
                TemplateEditorEdit(
                    text = editedText,
                    selectionStart = utf8ByteOffsetToUtf16Index(editedText, startByte),
                    selectionEnd = utf8ByteOffsetToUtf16Index(editedText, endByte),
                ),
            )
        }
        page.insertField.f = { index ->
            state.fields.getOrNull(index)?.let { field -> actions.onInsertField(field.mode) }
        }
    }
    Column(
        modifier = modifier.fillMaxSize().background(canvasColor(dark = isPlayerInDarkTheme())),
    ) {
        Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        Box(
            modifier = Modifier.weight(1f).fillMaxWidth()
                .windowInsetsPadding(WindowInsets.ime.union(WindowInsets.navigationBars)),
        ) {
            generatedScreenHost(fold = fold) {
                TemplateEditor(page, Modifier.fillMaxSize())
            }
        }
    }
}
