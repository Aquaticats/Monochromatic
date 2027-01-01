// What:     `package dev.monochromatic.musicplayer.core` places the editor state beside the template engine.
// Why:      The editor's values and transitions need no Compose runtime, so the host JVM can test them.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

//region Constants and stand-in tracks
// What:     `const val TEMPLATE_PREVIEW_ROW_COUNT: Int = 2` is how many library tracks the preview draws.
// Why:      Two rows, one analysed and one not, show what a template yields with and without a true peak.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEMPLATE_PREVIEW_ROW_COUNT = 2;
// ```
/** Number of library tracks the editor preview draws as rows. */
const val TEMPLATE_PREVIEW_ROW_COUNT: Int = 2

// What:     `const val TEMPLATE_SAMPLE_NOTE: String` says the preview shows stand-in values.
// Why:      D95 requires the editor to say so whenever the open library holds no track.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEMPLATE_SAMPLE_NOTE = "Your library has no tracks yet. These are sample values.";
// ```
/** Note drawn under the preview while the open library holds no track. */
const val TEMPLATE_SAMPLE_NOTE: String = "Your library has no tracks yet. These are sample values."

// What:     `const val TEMPLATE_LIBRARY_NOTE: String` says the preview rows come from the open library.
// Why:      The user should know whose tracks the preview is showing.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEMPLATE_LIBRARY_NOTE = "From your library.";
// ```
/** Note drawn under the preview while it shows tracks from the open library. */
const val TEMPLATE_LIBRARY_NOTE: String = "From your library."

// What:     `const val TEMPLATE_KEPT_NOTE: String` says the rows keep the last template that applied.
// Why:      While the text is invalid the rows do not change, and the note explains why.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEMPLATE_KEPT_NOTE = "Rows keep the last valid template.";
// ```
/** Note drawn under the preview while the typed template does not apply. */
const val TEMPLATE_KEPT_NOTE: String = "Rows keep the last valid template."

/** Note drawn under the preview while the kept last valid template shows no second line. */
const val TEMPLATE_KEPT_EMPTY_NOTE: String = "Rows keep the last valid template, which shows no second line."

/** Spoken name of the editor's Back target on Android. */
const val TEMPLATE_EDITOR_BACK_DESCRIPTION: String = "Back to Settings"

// What:     `const val TEMPLATE_FIELD_NO_VALUE_TEXT: String` is what the field list says for an empty field.
// Why:      D137 makes that line say the example track has no such value, because "No value yet" read as a value
//           still loading.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEMPLATE_FIELD_NO_VALUE_TEXT = "None for this track";
// ```
/** Line the field list shows for a field the example track has no value for (D137). */
const val TEMPLATE_FIELD_NO_VALUE_TEXT: String = "None for this track"

// What:     `val TEMPLATE_SAMPLE_TRACKS: List<PlayingTrackFields>` holds the stand-in tracks.
// Why:      D95 uses sample values only while the open library holds no track, and these two show
//           an analysed file and one not yet analysed.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEMPLATE_SAMPLE_TRACKS = [
//   { title: "Track title", len: 200, peak: "\u22121.0 dBTP", place: 1, total: 16 },
//   { title: "Track not analyzed yet", len: 200, peak: undefined, place: 2, total: 16 },
// ];
// ```
/** Stand-in tracks the preview uses while the open library holds no track. */
val TEMPLATE_SAMPLE_TRACKS: List<PlayingTrackFields> = listOf(
    PlayingTrackFields(
        track = TrackFields(
            title = "Track title",
            file = "File name",
            ext = "flac",
            folder = "Folder",
            path = "Folder/File name.flac",
            len = 200.0,
            peak = "−1.0 dBTP",
        ),
        placeInFolder = 1,
        tracksInFolder = 16,
    ),
    PlayingTrackFields(
        track = TrackFields(
            title = "Track not analyzed yet",
            file = "File name",
            ext = "flac",
            folder = "Folder",
            path = "Folder/File name.flac",
            len = 200.0,
            peak = null,
        ),
        placeInFolder = 2,
        tracksInFolder = 16,
    ),
)
//endregion

//region Values the editor passes around
// What:     `data class TemplateEditorEdit(...)` is one edit the field reports: the new text and selection.
// Why:      The field reports text and selection together, so one value carries both into the state.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateEditorEdit = { text: string; selectionStart: number; selectionEnd: number };
// ```
/** One edit the template field reports: the text after it and where the selection sits. */
data class TemplateEditorEdit(
    /** Whole template text after the edit. */
    val text: String,
    /** Selection start after the edit, in characters. */
    val selectionStart: Int,
    /** Selection end after the edit; equal to the start when there is only a caret. */
    val selectionEnd: Int,
)

// What:     `data class TemplatePreviewRow(...)` is one row the preview draws.
// Why:      The editor shows each track's title with the line the applied template yields for it.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplatePreviewRow = { title: string; supporting: string };
// ```
/** One preview row: a track's title and the line the applied template yields for it. */
data class TemplatePreviewRow(
    /** The track's title as the row shows it. */
    val title: String,
    /** The applied template's line for the track; empty when the template yields nothing. */
    val supporting: String,
)

// What:     `data class TemplateEditorFieldEntry(...)` is one insertable field of the field list.
// Why:      The list shows each field's name, the call a tap inserts, and a value to show what it holds.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateEditorFieldEntry = { label: string; mode: string; insert: string; value: string };
// ```
/** One insertable field: its label, its mode word, the call a tap inserts, and its value. */
data class TemplateEditorFieldEntry(
    /** Label the field list shows for the field. */
    val label: String,
    /** Mode word used inside the call, such as `len`. */
    val mode: String,
    /** Call text a tap inserts at the caret, such as `mi(len)`. */
    val insert: String,
    /** Value of the field for the first preview track; empty when that track has none. */
    val value: String,
)

// What:     `class TemplateEditorStateError(message: String)` signals a broken editor invariant.
// Why:      A stored template that stopped applying must fail loudly rather than show a wrong preview.
//
// In TS you'd write (pseudocode):
// ```ts
// class TemplateEditorStateError extends Error {}
// ```
/** Thrown when a stored editor value no longer holds the invariant the editor depends on. */
class TemplateEditorStateError(message: String) : IllegalStateException(message)
//endregion

//region The editor state
// What:     `data class TemplateEditorState(...)` holds both templates, the open one, its caret, and the preview.
// Why:      One immutable value lets the screen redraw from it and lets tests check each transition.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateEditorState = Readonly<{ kind: TemplateKind; drafts: Record<TemplateKind, string>;
//   lastValid: Record<TemplateKind, string>; selectionStart: number; selectionEnd: number;
//   fieldFocused: boolean; previewTracks: PlayingTrackFields[]; usesSampleValues: boolean }>;
// ```
/** The editor's whole state: both templates, the open one, its caret, focus, and the tracks it previews. */
data class TemplateEditorState(
    /** The template the editor is open on. */
    val kind: TemplateKind,
    /** Current text of each template as typed, including text that does not apply. */
    val drafts: Map<TemplateKind, String>,
    /** Last text of each template that applied; the rows show these. */
    val lastValid: Map<TemplateKind, String>,
    /** Selection start in the open template, in characters. */
    val selectionStart: Int,
    /** Selection end in the open template, in characters. */
    val selectionEnd: Int,
    /** Whether the template field has focus, which decides whether typing help is shown. */
    val fieldFocused: Boolean,
    /** The tracks the preview and validation read: library tracks, or stand-ins while the library is empty. */
    val previewTracks: List<PlayingTrackFields>,
    /** Whether the preview shows stand-in values because the open library holds no track. */
    val usesSampleValues: Boolean,
    /** Note drawn under the preview while it shows stand-in values, which says why they are shown. */
    val sampleNote: String = TEMPLATE_SAMPLE_NOTE,
) {
    // What:     `private var cachedSnapshot` holds the derived values of this exact state.
    // Why:      One edit reads every drawn value from one native call instead of one call per property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cachedSnapshot: TemplateSnapshot | null = null;
    // ```
    /** Derived values of this state, read from the shared crate once. */
    private var cachedSnapshot: TemplateSnapshot? = null

    // What:     `private fun snapshot()` returns this state's derived values.
    // Why:      Validation, mistakes, preview rows, fields, help and Settings lines share one native call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = () => cachedSnapshot ??= readSnapshot(
    //   text, kind, lastValid, lastValid, previewTracks, selectionEnd, fieldFocused);
    // ```
    /** Returns the shared crate's whole answer for this state, computing it on first read. */
    private fun snapshot(): TemplateSnapshot {
        /** The held snapshot, or null on this state's first read. */
        val held: TemplateSnapshot? = cachedSnapshot
        if (held != null) {
            return held
        }
        /** A fresh snapshot read from the shared crate in one call. */
        val read: TemplateSnapshot = TemplateBridge.editorSnapshot(
            text = text,
            kindIndex = kind.ordinal,
            lastTrackRows = lastValid.getValue(TemplateKind.TRACK_ROWS),
            lastPlaying = lastValid.getValue(TemplateKind.PLAYING_TRACK),
            tracks = previewTracks,
            selectionEnd = selectionEnd,
            focused = fieldFocused,
        )
        cachedSnapshot = read
        return read
    }
    // What:     `val text: String` is the open template's current text.
    // Why:      The field, the validation and the help all read the same text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get text(): string { return this.drafts[this.kind]; }
    // ```
    /** The open template's current text, as typed. */
    val text: String
        get() = drafts.getValue(kind)

    // What:     `val isValid: Boolean` tells whether the open template's current text applies.
    // Why:      Validity decides whether the text becomes the applied template and whether errors show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get isValid(): boolean { return this.snapshot.applies; }
    // ```
    /** Whether the open template's current text applies to every preview track. */
    val isValid: Boolean
        get() = snapshot().applies

    // What:     `val mistakeLines: List<String>` formats the current mistakes as plain sentences.
    // Why:      The editor shows every mistake in template order, named by the function at fault.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get mistakeLines(): string[] { return [...this.snapshot.mistakeLines]; }
    // ```
    /** One plain sentence per mistake of the open template's current text, in template order. */
    val mistakeLines: List<String>
        get() = snapshot().mistakeLines.toList()

    // What:     `val previewRows: List<TemplatePreviewRow>` gives each preview track its applied line.
    // Why:      The rows keep the last template that applied, so a mistake never changes what the rows show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get previewRows() { return this.previewTracks.map(t => ({ title: t.track.title, supporting: applied(t) })); }
    // ```
    /** Rows the preview draws, each with the last applied template's line for its track. */
    val previewRows: List<TemplatePreviewRow>
        get() {
            /** The held snapshot of this state. */
            val held: TemplateSnapshot = snapshot()
            /** The rows paired with their snapshot entries. */
            val rows: MutableList<TemplatePreviewRow> = mutableListOf()
            for (index in previewTracks.indices) {
                /** Whether the applied template showed text for this track. */
                val shown: Boolean = held.previewSupported.getOrElse(index) { 0 } != 0.toByte()
                /** Shown line or refusal text for this track. */
                val text: String = held.previewLines.getOrElse(index) { "" }
                if (!shown) {
                    throw TemplateEditorStateError(
                        "The applied " + kind.label + " template no longer applies: " + text,
                    )
                }
                rows.add(TemplatePreviewRow(title = previewTracks[index].track.title, supporting = text))
            }
            return rows
        }

    // What:     `val previewNotes: List<String>` gives the plain notes drawn under the preview.
    // Why:      The note says where the rows come from; the kept-template note has a reserved line of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get previewNotes(): string[] { return [usesSample ? SAMPLE_NOTE : LIBRARY_NOTE]; }
    // ```
    /** Notes under the preview: its source note alone. */
    val previewNotes: List<String>
        get() = listOf(if (usesSampleValues) sampleNote else TEMPLATE_LIBRARY_NOTE)

    // What:     `val keptNote: String` gives the note on the reserved line under the notes.
    // Why:      While the typed text does not apply the rows keep the last valid template, and the note says so;
    //           it names when that kept template shows no second line so empty rows never read as broken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get keptNote(): string { return valid ? "" : firstKeptLine.trim() === "" ? KEPT_EMPTY_NOTE : KEPT_NOTE; }
    // ```
    /** Note on the reserved line under the notes, empty while the typed template applies. */
    val keptNote: String
        get() {
            if (isValid) {
                return ""
            }
            /** The held snapshot of this state's derived values. */
            val held: TemplateSnapshot = snapshot()
            /** Whether the kept template showed a line for the first preview track. */
            val shown: Boolean = held.previewSupported.getOrElse(0) { 0 } != 0.toByte()
            /** The kept line of the first preview track, or empty when it showed none. */
            val line: String = held.previewLines.getOrElse(0) { "" }
            return if (shown && line.trim().isEmpty()) TEMPLATE_KEPT_EMPTY_NOTE else TEMPLATE_KEPT_NOTE
        }

    // What:     `val fields: List<TemplateEditorFieldEntry>` lists the open template's insertable fields.
    // Why:      The field list shows each field's value for the first preview track, so the user sees what it holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get fields() { return kind.fields.map(f => ({ label, mode, insert: `mi(${mode})`, value })); }
    // ```
    /** The insertable fields of the open template, each with its value for the first preview track. */
    val fields: List<TemplateEditorFieldEntry>
        get() {
            /** The field values the shared crate computed for the first preview track. */
            val values: Array<String> = snapshot().fieldValues
            return kind.fields.mapIndexed { index, field ->
                TemplateEditorFieldEntry(
                    label = field.label,
                    mode = field.mode,
                    insert = "mi(" + field.mode + ")",
                    value = values.getOrElse(index) { "" },
                )
            }
        }

    // What:     `val help: TemplateHelp?` is the typing help for the call around the caret.
    // Why:      Help is shown only while the field has focus, because only then is the caret typing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get help() { return this.fieldFocused ? helpAt(this.text, this.selectionEnd, fields) : undefined; }
    // ```
    /** Help for the call around the caret, or null when the field has no focus or the caret is outside a call. */
    val help: TemplateHelp?
        get() {
            if (!fieldFocused) {
                return null
            }
            /** The held snapshot of this state. */
            val held: TemplateSnapshot = snapshot()
            if (!held.helpPresent) {
                return null
            }
            return TemplateHelp(
                name = held.helpName,
                signature = held.helpSignature,
                parameter = held.helpParameter,
                description = held.helpDescription,
            )
        }

    // What:     `val canReset: Boolean` tells whether the open template differs from its default.
    // Why:      The way back to the default is offered only when there is something to go back from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get canReset(): boolean { return this.text !== this.kind.defaultTemplate; }
    // ```
    /** Whether the way back to the default is offered, which is when the text differs from the default. */
    val canReset: Boolean
        get() = text != kind.defaultTemplate

    // What:     `val settingsLines: Map<TemplateKind, String>` gives each template's line for Settings.
    // Why:      The Settings page lists each template with the line it currently produces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get settingsLines() { return Object.fromEntries(kinds.map(k => [k, settingsLine(k)])); }
    // ```
    /** The line each template currently yields for the first preview track, keyed by template. */
    val settingsLines: Map<TemplateKind, String>
        get() {
            /** The held snapshot of this state. */
            val held: TemplateSnapshot = snapshot()
            /** Lines of both templates keyed by their kind. */
            val result: MutableMap<TemplateKind, String> = linkedMapOf()
            for (template in TemplateKind.entries) {
                result[template] = settingsLineFrom(held, template)
            }
            return result
        }

    // What:     `fun settingsLine(template: TemplateKind): String` gives one template's current line.
    // Why:      Settings shows the applied template on the first preview track, so its effect is visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // settingsLine(template: TemplateKind): string { return applied(template, this.previewTracks[0]); }
    // ```
    /** The line one template currently yields for the first preview track. */
    fun settingsLine(template: TemplateKind): String = settingsLineFrom(snapshot(), template)

    // What:     `private fun settingsLineFrom(snapshot, template)` reads one template's Settings line from a snapshot.
    // Why:      Both settingsLines and settingsLine share which snapshot slot and which error message to use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settingsLineFrom = (snapshot, template) => snapshot.settingsLines[template];
    // ```
    /** Returns one template's line, or throws when the stored applied template no longer applies. */
    private fun settingsLineFrom(held: TemplateSnapshot, template: TemplateKind): String {
        /** Index of the template in the snapshot arrays. */
        val index: Int = template.ordinal
        /** Whether the template showed a line. */
        val shown: Boolean = held.settingsSupported.getOrElse(index) { 0 } != 0.toByte()
        /** Shown line or refusal text. */
        val text: String = held.settingsLines.getOrElse(index) { "" }
        if (!shown) {
            throw TemplateEditorStateError(
                "The applied " + template.label + " template no longer applies: " + text,
            )
        }
        return text
    }

    // What:     `fun withEdit(edit: TemplateEditorEdit): TemplateEditorState` applies one field edit.
    // Why:      The typed text always becomes the draft, and it becomes the applied template only when it applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withEdit(edit: Edit): State { /* draft = text; applied = valid ? text : applied; clamp caret */ }
    // ```
    /** Applies one edit from the field; the last template that applied stays when the new text does not. */
    fun withEdit(edit: TemplateEditorEdit): TemplateEditorState {
        /** Caret start clamped into the edited text. */
        val start: Int = clampOffset(edit.selectionStart, edit.text)
        /** Caret end clamped into the edited text. */
        val end: Int = clampOffset(edit.selectionEnd, edit.text)
        /** One native call giving validation and every drawn value for the edited text. */
        val read: TemplateSnapshot = TemplateBridge.editorSnapshot(
            text = edit.text,
            kindIndex = kind.ordinal,
            lastTrackRows = lastValid.getValue(TemplateKind.TRACK_ROWS),
            lastPlaying = lastValid.getValue(TemplateKind.PLAYING_TRACK),
            tracks = previewTracks,
            selectionEnd = end,
            focused = fieldFocused,
        )
        /** The next state; its cached snapshot avoids a second call on its first read. */
        val next: TemplateEditorState = copy(
            drafts = drafts + (kind to edit.text),
            lastValid = if (read.applies) lastValid + (kind to edit.text) else lastValid,
            selectionStart = start,
            selectionEnd = end,
        )
        next.cachedSnapshot = read
        return next
    }

    // What:     `fun insertField(mode: String): TemplateEditorState` puts one field's call at the caret.
    // Why:      The field list inserts at the caret, so the user builds a template without typing a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // insertField(mode: string): State { return this.insertCall(`mi(${mode})`, caretInCall); }
    // ```
    /** Puts the call that reads one field at the caret, replacing any selection. */
    fun insertField(mode: String): TemplateEditorState {
        /** The call text that reads the field. */
        val call: String = "mi(" + mode + ")"
        return insertCall(call = call, caretInCall = call.length)
    }

    // What:     `fun insertFunction(name: String): TemplateEditorState` puts an empty call at the caret.
    // Why:      The editor can insert any template function by name, with the caret inside its brackets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // insertFunction(name: string): State { return this.insertCall(`${name}()`, name.length + 1); }
    // ```
    /** Puts an empty call of one function at the caret, with the caret placed inside its brackets. */
    fun insertFunction(name: String): TemplateEditorState =
        insertCall(call = name + "()", caretInCall = name.length + 1)

    // What:     `fun resetToDefault(): TemplateEditorState` restores the open template's default text.
    // Why:      The way back to the default must always work, and the default always applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resetToDefault(): State { return this.withEdit({ text: this.kind.defaultTemplate, ... }); }
    // ```
    /** Replaces the open template's text with its default and puts the caret at its end. */
    fun resetToDefault(): TemplateEditorState {
        /** The default text of the open template. */
        val defaultText: String = kind.defaultTemplate
        return withEdit(
            TemplateEditorEdit(
                text = defaultText,
                selectionStart = defaultText.length,
                selectionEnd = defaultText.length,
            ),
        )
    }

    // What:     `fun open(template: TemplateKind): TemplateEditorState` opens one template for editing.
    // Why:      Settings opens an editor per template, and each keeps its own text while the other is open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // open(template: TemplateKind): State { return { ...this, kind: template, fieldFocused: false }; }
    // ```
    /** Opens one template with the caret at the end of its text and no focus in the field. */
    fun open(template: TemplateKind): TemplateEditorState {
        /** Length of the template's current text, where the caret rests. */
        val length: Int = drafts.getValue(template).length
        return copy(kind = template, selectionStart = length, selectionEnd = length, fieldFocused = false)
    }

    // What:     `fun withFocus(focused: Boolean): TemplateEditorState` records whether the field has focus.
    // Why:      Typing help appears only with focus, so focus changes must reach the state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withFocus(focused: boolean): State { return { ...this, fieldFocused: focused }; }
    // ```
    /** Records whether the template field has keyboard focus. */
    fun withFocus(focused: Boolean): TemplateEditorState = copy(fieldFocused = focused)

    // What:     `private fun insertCall(...)` replaces the selection with a call.
    // Why:      Outside a formula the call is wrapped in dollar signs, or it would show as literal text.
    // Why:      A call written outside a formula would show as literal text, so the editor adds the delimiters itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function insertCall(text, start, end, call, caretInCall) { /* wrap with $ outside a formula */ }
    // ```
    /** Replaces the selection with the call, wrapping it in dollar signs when the caret is outside a formula. */
    private fun insertCall(call: String, caretInCall: Int): TemplateEditorState {
        /** Lower end of the selection, where the inserted text starts. */
        val start: Int = clampOffset(minOf(selectionStart, selectionEnd), text)
        /** Upper end of the selection, which the inserted text replaces. */
        val end: Int = clampOffset(maxOf(selectionStart, selectionEnd), text)
        /** Whether the insertion point is inside a formula, where the call needs no delimiters. */
        val inside: Boolean = insideFormula(text, start)
        /** The text that replaces the selection, with delimiters when the insertion point is outside a formula. */
        val inserted: String = if (inside) call else "\$" + call + "\$"
        /** Characters before the call inside the inserted text: one opening dollar sign when wrapped. */
        val prefix: Int = if (inside) 0 else 1
        /** The whole template text after the insertion. */
        val next: String = text.substring(0, start) + inserted + text.substring(end)
        /** The caret offset just inside the call's own text. */
        val caret: Int = start + prefix + caretInCall
        return withEdit(TemplateEditorEdit(text = next, selectionStart = caret, selectionEnd = caret))
    }


    // What:     `companion object` holds the constructor that starts an editor.
    // Why:      Starting the editor needs the library's tracks, which only the caller knows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // namespace TemplateEditorState { function initial(libraryTracks): State { ... } }
    // ```
    /** Holds the function that starts an editor from the library's tracks. */
    companion object {
        // What:     `fun initial(libraryTracks: List<PlayingTrackFields>): TemplateEditorState` starts the editor.
        // Why:      The editor opens on the track rows template at its default, previewing the library or stand-ins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function initial(libraryTracks: PlayingTrackFields[]): State { ... }
        // ```
        /** Starts the editor with both templates at their defaults and the preview drawn from the library. */
        fun initial(libraryTracks: List<PlayingTrackFields>): TemplateEditorState {
            /** Whether the open library holds no track, so the preview uses stand-in values. */
            val usesSample: Boolean = libraryTracks.isEmpty()
            /** Tracks the preview and validation read: the first library tracks, or the stand-ins. */
            val tracks: List<PlayingTrackFields> = if (usesSample) {
                TEMPLATE_SAMPLE_TRACKS
            } else {
                libraryTracks.take(TEMPLATE_PREVIEW_ROW_COUNT)
            }
            /** Each template's default text, which is both its current text and its last applied text. */
            val defaults: Map<TemplateKind, String> = TemplateKind.entries.associateWith { template ->
                template.defaultTemplate
            }
            /** Caret offset at the end of the track rows default, where the editor starts. */
            val end: Int = TemplateKind.TRACK_ROWS.defaultTemplate.length
            return TemplateEditorState(
                kind = TemplateKind.TRACK_ROWS,
                drafts = defaults,
                lastValid = defaults,
                selectionStart = end,
                selectionEnd = end,
                fieldFocused = false,
                previewTracks = tracks,
                usesSampleValues = usesSample,
            )
        }
    }
}
//endregion

//region Private helpers
// What:     `private fun clampOffset(...)` keeps a caret offset inside the text.
// Why:      The field can report offsets past the end after an edit, and the state must never hold them.
//
// In TS you'd write (pseudocode):
// ```ts
// const clampOffset = (offset: number, text: string) => Math.min(Math.max(offset, 0), text.length);
// ```
/** Limits a caret offset to the range from the start of the text to its end. */
private fun clampOffset(offset: Int, text: String): Int = offset.coerceIn(0, text.length)

// What:     `private fun insideFormula(...)` tells whether a caret offset lies inside a formula.
// Why:      Field calls go bare inside a formula and wrapped in dollar signs outside one.
//
// In TS you'd write (pseudocode):
// ```ts
// const insideFormula = (text, caret) => parse(text).parts.some(p => isFormula(p) && inSpan(caret, p));
// ```
/** Whether the caret offset sits inside one of the text's formulas. */
private fun insideFormula(text: String, caret: Int): Boolean = TemplateBridge.insideFormula(text, caret)
//endregion
