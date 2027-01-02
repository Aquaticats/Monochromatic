// What:     `package dev.monochromatic.musicplayer` places the window's template page beside the host that calls it.
// Why:      The host owns the templates; the window draws the open page and the wide list's choice.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable
import dev.monochromatic.musicplayer.core.TEMPLATE_EDITOR_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.TemplateEditorEdit
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.generated.support.utf16IndexToUtf8ByteOffset
import dev.monochromatic.musicplayer.generated.support.utf8ByteOffsetToUtf16Index

// What:     `fun wholeWindowEditor(window, editor, route, settingsSelection, ...)` hands the open template over and
//           takes its changes.
// Why:      The host applies each edit, so the page stays a drawing of the one open editor state.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowEditor(window, editor, route, settingsSelection, ...): void {
//   useEffect(() => { /* write each property that differs */ });
// }
// ```
/**
 * Hands the open template of [editor] to [window] and sends the template page's and the wide list's changes to the
 * host.
 */
@Composable
internal fun wholeWindowEditor(
    // The generated window.
    window: WholeWindow,
    // The editor view on the stored templates, with its preview drawn from the library.
    editor: TemplateEditorState,
    // The page the host has open.
    route: PlayerRoute,
    // Template the wide Settings list marks, kept by the host across a turn.
    settingsSelection: TemplateKind,
    // Opens one template's narrow page.
    onOpenTemplate: (TemplateKind) -> Unit,
    // Chooses the template the wide pane edits.
    onSelectTemplate: (TemplateKind) -> Unit,
    // Applies one edit of the open template.
    onEdit: (TemplateEditorState, TemplateEditorEdit) -> Unit,
    // Records whether the template field has focus.
    onFocusChanged: (TemplateEditorState, Boolean) -> Unit,
    // Inserts the mode word of the tapped field row.
    onInsertField: (TemplateEditorState, String) -> Unit,
    // Restores the open template's default text.
    onReset: (TemplateEditorState) -> Unit,
    // Returns to Settings.
    onBack: () -> Unit,
) {
    CompositionTestHook.record("wholeWindowEditor")
    // What:     `routeKind` is the template a restored editor route names, or null when the route names another page.
    // Why:      A restored narrow page must edit its own template, while the wide page edits the list's choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const routeKind = route.kind === "templateEditor" ? route.template : null;
    // ```
    /** Template kind a restored editor route names, or null when the route is not the narrow editor. */
    val routeKind: TemplateKind? = (route as? PlayerRoute.TemplateEditor)?.kind
    // What:     `shownKind` is the template whose editor stands on screen.
    // Why:      The narrow page uses its route's kind and the wide pane uses the list's selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shownKind = routeKind ?? settingsSelection;
    // ```
    /** Template whose editor is shown: the route's own, else the wide page's selection. */
    val shownKind: TemplateKind = routeKind ?: settingsSelection
    // What:     `opened` is the editor view open on the shown template.
    // Why:      After a restore the stored editor may name the other template, and its caret belongs to that one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = editor.kind === shownKind ? editor : editor.open(shownKind);
    // ```
    /** Editor view opened on the shown template, with its caret at that template's end. */
    val opened: TemplateEditorState = if (editor.kind == shownKind) editor else editor.open(shownKind)
    // What:     `anchor` and `cursor` are the field's selection in UTF-8 bytes, as Slint reports and accepts it.
    // Why:      The shared state counts characters while the window's field counts bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchor = utf16IndexToUtf8ByteOffset(opened.text, opened.selectionStart);
    // const cursor = utf16IndexToUtf8ByteOffset(opened.text, opened.selectionEnd);
    // ```
    /** The field's selection anchor in UTF-8 bytes. */
    val anchor: Int = utf16IndexToUtf8ByteOffset(opened.text, opened.selectionStart)
    /** The field's caret in UTF-8 bytes. */
    val cursor: Int = utf16IndexToUtf8ByteOffset(opened.text, opened.selectionEnd)
    handToWindow("editor") {
        window.state.settingsSelected.setIfChanged(TemplateKind.entries.indexOf(shownKind))
        window.state.settingsOpenTemplate.f = { index ->
            TemplateKind.entries.getOrNull(index)?.let { kind -> onOpenTemplate(kind) }
        }
        window.state.settingsSelectTemplate.f = { index ->
            TemplateKind.entries.getOrNull(index)?.let { kind -> onSelectTemplate(kind) }
        }
        window.state.editorTitle.setIfChanged(opened.kind.label)
        // The selection goes first: the page applies it when the text changes, and the previous template's offsets
        // may not fit this template's text.
        window.state.editorSelectionAnchorByte.setIfChanged(anchor)
        window.state.editorSelectionCursorByte.setIfChanged(cursor)
        window.state.editorText.setIfChanged(opened.text)
        window.state.editorPreviewRows.setIfChanged(previewRowsOf(opened.previewRows))
        window.state.editorMistakes.setIfChanged(opened.mistakeLines)
        window.state.editorHasHelp.setIfChanged(opened.help != null)
        window.state.editorHelpSignature.setIfChanged(opened.help?.signature ?: "")
        window.state.editorHelpSignatureSegments.setIfChanged(helpSignatureSegmentsOf(opened.help))
        window.state.editorHelpDescription.setIfChanged(opened.help?.description ?: "")
        window.state.editorFields.setIfChanged(fieldRowsOf(opened.fields))
        window.state.editorNotes.setIfChanged(opened.previewNotes)
        window.state.editorKeptNote.setIfChanged(opened.keptNote)
        window.state.editorCanReset.setIfChanged(opened.canReset)
        window.state.editorPlainKeyboard.setIfChanged(true)
        window.state.editorBackSpokenName.setIfChanged(TEMPLATE_EDITOR_BACK_DESCRIPTION)
        window.state.editorTextEdited.f = { editedText, startByte, endByte ->
            onEdit(
                opened,
                TemplateEditorEdit(
                    text = editedText,
                    selectionStart = utf8ByteOffsetToUtf16Index(editedText, startByte),
                    selectionEnd = utf8ByteOffsetToUtf16Index(editedText, endByte),
                ),
            )
        }
        window.state.editorFocusChanged.f = { focused -> onFocusChanged(opened, focused) }
        window.state.editorInsertField.f = { index ->
            opened.fields.getOrNull(index)?.let { field -> onInsertField(opened, field.mode) }
        }
        window.state.editorReset.f = { onReset(opened) }
        window.state.editorBack.f = { onBack() }
    }
}
