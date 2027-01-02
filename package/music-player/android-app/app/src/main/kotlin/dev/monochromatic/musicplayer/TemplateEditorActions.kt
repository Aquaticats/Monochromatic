// Callbacks the template editor reports to the host that owns the state: one edit, a focus change, an inserted
// field's mode, a reset to the default and a return to Settings.

// What:     `package dev.monochromatic.musicplayer` places this record beside the other Android screen wrappers.
// Why:      the template editor wrapper builds it and the generated page reports through its callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import dev.monochromatic.musicplayer.core.TemplateEditorEdit` names one edit the field reports.
// Why:      the field's byte offsets are converted to the character offsets the shared state expects.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TemplateEditorEdit } from "./core/TemplateEditorState";
// ```
import dev.monochromatic.musicplayer.core.TemplateEditorEdit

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
