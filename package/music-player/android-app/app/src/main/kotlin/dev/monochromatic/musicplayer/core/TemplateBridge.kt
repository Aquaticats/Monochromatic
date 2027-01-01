// Thin Kotlin bindings to the shared row-templates crate.
// The parser, evaluator, mistake sentences, typing help and parsed-template cache live in Rust;
// this file only carries their values across JNI and holds the data types the Android app passes around.

// What:     `package dev.monochromatic.musicplayer.core` places the bindings beside the editor state and rows.
// Why:      The row templates are core values with no Android framework types, so the host JVM tests them.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.NativeBridge` names the JNI entry points.
// Why:      Every native call goes through one object so a test can count the calls across the border.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NativeBridge } from "../NativeBridge";
// ```
import dev.monochromatic.musicplayer.NativeBridge

// What:     `private const val TEMPLATE_FIELD_STRIDE: Int = 3` is how many strings one field entry carries.
// Why:      the native field table holds a mode, label and description for each field.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEMPLATE_FIELD_STRIDE = 3;
// ```
/** Number of strings one template field entry occupies in the flattened kind table. */
private const val TEMPLATE_FIELD_STRIDE: Int = 3

//region Template vocabulary from the shared crate
// What:     `data class TemplateField(...)` is one field a template may read.
// Why:      The editor's field list shows its label and its value for the example track.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateField = { mode: string; label: string; description: string };
// ```
/** One field a template may read, named by the mode word used inside `mi(...)`. */
data class TemplateField(
    /** Mode word used inside `mi(...)`. */
    val mode: String,
    /** Label the field list shows for the field. */
    val label: String,
    /** Sentence the editor help shows for the field. */
    val description: String,
)

// What:     `data class TemplateKindDefinition(...)` holds one template's label, default and fields.
// Why:      It lets the enum entries read all three from one native call at process start.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateKindDefinition = { label: string; defaultTemplate: string; fields: TemplateField[] };
// ```
/** One template's heading, default text and field list as the shared crate defines them. */
private data class TemplateKindDefinition(
    /** Heading Settings shows for this template. */
    val label: String,
    /** Text the template starts from before the user edits it. */
    val defaultTemplate: String,
    /** Fields the template may read; a field outside this list is refused. */
    val fields: List<TemplateField>,
)

// What:     `private fun templateKindDefinition(kindIndex: Int)` reads one template's table entry from Rust.
// Why:      The Android app must show the same labels, defaults and field descriptions as the desktop.
//
// In TS you'd write (pseudocode):
// ```ts
// function templateKindDefinition(kindIndex: number): TemplateKindDefinition { /* native table read */ }
// ```
/** Reads one template's label, default template and field triples from the shared crate through one native call. */
private fun templateKindDefinition(kindIndex: Int): TemplateKindDefinition {
    /** Flattened native reply: label, default template, then mode, label and description triples. */
    val info: Array<String> = TemplateBridge.kindInfo(kindIndex)
    /** Fields assembled from the triples after the first two entries. */
    val fields: MutableList<TemplateField> = mutableListOf()
    /** Position of the first field triple in [info]. */
    var index: Int = 2
    while (index + 2 < info.size) {
        fields.add(
            TemplateField(
                mode = info[index],
                label = info[index + 1],
                description = info[index + 2],
            ),
        )
        index += TEMPLATE_FIELD_STRIDE
    }
    return TemplateKindDefinition(
        label = info[0],
        defaultTemplate = info[1],
        fields = fields,
    )
}

// What:     `enum class TemplateKind` names the two templates Settings lists.
// Why:      Routes, saved templates and the editor state are keyed by this closed set of two kinds.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateKind = "TRACK_ROWS" | "PLAYING_TRACK";
// ```
/** Each template Settings lists, with its heading, default text, and the fields it may use. */
enum class TemplateKind(
    /** Label, default text and field list of this kind, read once from the shared crate. */
    private val definition: TemplateKindDefinition,
) {
    /** Supporting text for each track row in the library. */
    TRACK_ROWS(templateKindDefinition(0)),

    /** Supporting text for the track that is playing. */
    PLAYING_TRACK(templateKindDefinition(1));

    /** Heading Settings shows for this template. */
    val label: String get() = definition.label

    /** Text the template starts from before the user edits it. */
    val defaultTemplate: String get() = definition.defaultTemplate

    /** Fields the template may read; a field outside this list is refused. */
    val fields: List<TemplateField> get() = definition.fields
}

// What:     `val DEFAULT_TRACK_TEMPLATE` is the supporting line a track row starts with.
// Why:      Callers omit a template argument when they want the shared crate's default text.
//
// In TS you'd write (pseudocode):
// ```ts
// const DEFAULT_TRACK_TEMPLATE = TemplateKind.TRACK_ROWS.defaultTemplate;
// ```
/** Default text for the track rows template. */
val DEFAULT_TRACK_TEMPLATE: String get() = TemplateKind.TRACK_ROWS.defaultTemplate

// What:     `data class TemplateHelp(...)` is the call and argument around the caret.
// Why:      The editor shows the signature and argument sentence under the template field.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateHelp = { name: string; signature: string; parameter: string; description: string };
// ```
/** Signature and argument the caret is inside, as the shared crate reports them. */
data class TemplateHelp(
    /** The function name as written. */
    val name: String,
    /** The call shape, such as `tf(seconds, [format])`. */
    val signature: String,
    /** The argument name the caret is in. */
    val parameter: String,
    /** The argument's help sentence for this template. */
    val description: String,
)
//endregion

//region Track values
// What:     `data class TrackFields(...)` holds one track's own values for the track rows template.
// Why:      Each field has a fixed type, and a missing duration or peak is null rather than an absent key.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackFields = { title: string; file: string; ext: string; folder: string; path: string;
//   len?: number; peak?: string };
// ```
/** One track's fields as the track rows template reads them. */
data class TrackFields(
    /** The name the row shows as its title. */
    val title: String,
    /** The file name without its extension. */
    val file: String,
    /** The file extension. */
    val ext: String,
    /** The folder that holds the file. */
    val folder: String,
    /** The path from the library root. */
    val path: String,
    /** The duration in seconds, or null when unknown. */
    val len: Double?,
    /** The true peak text with its unit, or null before analysis. */
    val peak: String?,
)

// What:     `data class PlayingTrackFields(...)` adds the place and folder total to a track.
// Why:      The playing template reads the same seven fields plus `track` and `total`.
//
// In TS you'd write (pseudocode):
// ```ts
// type PlayingTrackFields = TrackFields & { track?: number; total?: number };
// ```
/** The playing track: its own fields, and where it sits in its folder. */
data class PlayingTrackFields(
    /** The track's own fields. */
    val track: TrackFields,
    /** Where the track is in its folder, counting from 1, or null when unknown. */
    val placeInFolder: Int?,
    /** How many tracks the folder holds, or null when unknown. */
    val tracksInFolder: Int?,
)
//endregion

//region JNI reply objects
// What:     `class TemplateSnapshot` is the whole answer one editor state reads from the shared crate.
// Why:      One native call per state edit returns validation, mistakes, preview lines, fields,
//           help and Settings lines, so typing crosses the border once instead of once per drawn property.
//
// In TS you'd write (pseudocode):
// ```ts
// type TemplateSnapshot = { applies: boolean; mistakeLines: string[]; ... };
// ```
/** One snapshot of every derived value the template editor draws, filled by Rust in one native call. */
class TemplateSnapshot {
    /** Whether the draft applies to every preview track. */
    var applies: Boolean = false

    /** Plain mistake sentences of the draft, in template order. */
    var mistakeLines: Array<String> = emptyArray()

    /** One byte per preview track: 1 when the applied template showed that line, 0 for a refusal. */
    var previewSupported: ByteArray = byteArrayOf()

    /** Applied preview line or refusal text, per preview track. */
    var previewLines: Array<String> = emptyArray()

    /** One byte per template kind in `TemplateKind.entries` order: 1 when its Settings line showed, 0 for a refusal. */
    var settingsSupported: ByteArray = byteArrayOf()

    /** Settings line or refusal text, in `TemplateKind.entries` order. */
    var settingsLines: Array<String> = emptyArray()

    /** Value text of each field of the open template for the first preview track, in field order. */
    var fieldValues: Array<String> = emptyArray()

    /** Whether help applies at the caret. */
    var helpPresent: Boolean = false

    /** Help function name, when [helpPresent] is true. */
    var helpName: String = ""

    /** Help signature, when [helpPresent] is true. */
    var helpSignature: String = ""

    /** Help argument name, when [helpPresent] is true. */
    var helpParameter: String = ""

    /** Help argument sentence, when [helpPresent] is true. */
    var helpDescription: String = ""
}
//endregion

//region Row evaluation helpers
// What:     `data class RowLineInput(...)` is one row's inputs for a supporting-line batch.
// Why:      the rows of a screen cross JNI together with their own path, folder and measure.
//
// In TS you'd write (pseudocode):
// ```ts
// type RowLineInput = { path: string; folder: string; measure: TrackMeasure | null; unplayable: boolean };
// ```
/** One row's path, effective folder, measure and unplayable flag for one batch call. */
internal data class RowLineInput(
    /** Display path of the row's track. */
    val path: String,
    /** Effective folder name for the folder field. */
    val folder: String,
    /** Measure of the row's track, or null while unread. */
    val measure: TrackMeasure?,
    /** Whether the song could not be played, which shows the unplayable mark. */
    val unplayable: Boolean,
)

// What:     `fun rowLineTexts(template, inputs)` evaluates one track rows template for a batch of rows.
// Why:      the shared crate fills each row, so one crossing fills a screen.
//
// In TS you'd write (pseudocode):
// ```ts
// function rowLineTexts(template: string, inputs: RowLineInput[]): (string | null)[] { /* native batch call */ }
// ```
/** Returns one trimmed line or null per input row, in input order. */
internal fun rowLineTexts(
    template: String,
    inputs: List<RowLineInput>,
): List<String?> {
    /** Number of rows in this batch; every parallel array has one entry per row. */
    val count: Int = inputs.size
    /** Display paths of the batch rows. */
    val paths: Array<String> = Array(count) { index -> inputs[index].path }
    /** Effective folder names of the batch rows. */
    val folders: Array<String> = Array(count) { index -> inputs[index].folder }
    /** Durations of the batch rows, NaN where absent. */
    val lengths: DoubleArray = DoubleArray(count) { index -> inputs[index].measure?.durationSec ?: Double.NaN }
    /** Whether each row's duration is present. */
    val lengthPresent: ByteArray =
        ByteArray(count) { index -> if (inputs[index].measure?.durationSec == null) 0 else 1 }
    /** Exact peak values in dBTP, NaN where absent. */
    val peakDbtps: DoubleArray = DoubleArray(count) { index -> inputs[index].measure?.peakDbtp ?: Double.NaN }
    /** Whether each row has a peak value. */
    val peakPresent: ByteArray = ByteArray(count) { index -> if (inputs[index].measure?.peakDbtp == null) 0 else 1 }
    /** Whether each row's peak is exact. */
    val peakExact: ByteArray = ByteArray(count) { index -> if (inputs[index].measure?.peakExact == true) 1 else 0 }
    /** Whether each row's song could not be played. */
    val unplayable: ByteArray = ByteArray(count) { index -> if (inputs[index].unplayable) 1 else 0 }
    /** Native batch reply; empty text means the template showed no line for that row. */
    val lines: Array<String> = TemplateBridge.rowLines(
        template = template,
        paths = paths,
        folders = folders,
        lengths = lengths,
        lengthPresent = lengthPresent,
        peakDbtps = peakDbtps,
        peakPresent = peakPresent,
        peakExact = peakExact,
        unplayable = unplayable,
    )
    return lines.map { line -> line.ifEmpty { null } }
}

// What:     `fun evaluateTemplateText` returns the shown text of one template evaluation.
// Why:      the deck line and stored-template validation read one evaluation without a Kotlin copy of the engine.
//
// In TS you'd write (pseudocode):
// ```ts
// function evaluateTemplateText(template, playing, fields, place, total): string | null { /* native call */ }
// ```
/** Returns the template's shown text, possibly empty, or null when the template is refused. */
internal fun evaluateTemplateText(
    template: String,
    fields: TrackFields,
    playing: Boolean = false,
    placeInFolder: Int? = null,
    tracksInFolder: Int? = null,
): String? {
    /** Native reply that starts with S for a shown line and R for a refusal, carrying both outcomes. */
    val reply: String = TemplateBridge.evaluate(
        template = template,
        playing = playing,
        fields = fields,
        placeInFolder = placeInFolder,
        tracksInFolder = tracksInFolder,
    )
    if (!reply.startsWith("S")) {
        return null
    }
    return reply.substring(1)
}
//endregion

//region Native bridge with a call counter
// What:     `object TemplateBridge` wraps every template JNI call and counts the crossings.
// Why:      Tests and measurements read the count to prove one call fills a screen of rows or one edit,
//           and no production caller sees a second way across the border.
//
// In TS you'd write (pseudocode):
// ```ts
// const TemplateBridge = { callCount: 0, rowLines(...) { callCount += 1; return native... } };
// ```
/** All calls into the shared row-templates crate through JNI, with a count of the crossings. */
internal object TemplateBridge {
    /** Number of template calls made across the border since the process or test reset it. */
    @JvmField
    var callCount: Long = 0

    /** Reads one template kind's label, default and field table. */
    fun kindInfo(kindIndex: Int): Array<String> {
        callCount += 1
        return NativeBridge.nativeTemplateKindInfo(kindIndex)
    }

    /** Reads one editor state's whole derived snapshot in one call. */
    fun editorSnapshot(
        text: String,
        kindIndex: Int,
        lastTrackRows: String,
        lastPlaying: String,
        tracks: List<PlayingTrackFields>,
        selectionEnd: Int,
        focused: Boolean,
    ): TemplateSnapshot {
        /** Number of preview tracks carried in parallel arrays; one call keeps every field together. */
        val count: Int = tracks.size
        /** Titles of the preview tracks, in preview order. */
        val titles: Array<String> = Array(count) { index -> tracks[index].track.title }
        /** File names of the preview tracks. */
        val files: Array<String> = Array(count) { index -> tracks[index].track.file }
        /** Extensions of the preview tracks. */
        val exts: Array<String> = Array(count) { index -> tracks[index].track.ext }
        /** Folders of the preview tracks. */
        val folders: Array<String> = Array(count) { index -> tracks[index].track.folder }
        /** Paths of the preview tracks. */
        val paths: Array<String> = Array(count) { index -> tracks[index].track.path }
        /** Durations of the preview tracks, with NaN where a track has none. */
        val lengths: DoubleArray = DoubleArray(count) { index -> tracks[index].track.len ?: Double.NaN }
        /** Whether each preview track has a duration, since NaN is also a value a track may carry. */
        val lengthPresent: ByteArray = ByteArray(count) { index -> if (tracks[index].track.len == null) 0 else 1 }
        /** Peak texts of the preview tracks, with an empty text where a track has none. */
        val peaks: Array<String> = Array(count) { index -> tracks[index].track.peak.orEmpty() }
        /** Places in their folders, with 0 where unknown. */
        val places: IntArray = IntArray(count) { index -> tracks[index].placeInFolder ?: 0 }
        /** Whether each preview track has a place in its folder. */
        val placePresent: ByteArray = ByteArray(count) { index -> if (tracks[index].placeInFolder == null) 0 else 1 }
        /** Folder totals, with 0 where unknown. */
        val totals: IntArray = IntArray(count) { index -> tracks[index].tracksInFolder ?: 0 }
        /** Whether each preview track has a folder total. */
        val totalPresent: ByteArray = ByteArray(count) { index -> if (tracks[index].tracksInFolder == null) 0 else 1 }
        callCount += 1
        return NativeBridge.nativeTemplateEditorSnapshot(
            text = text,
            kind = kindIndex,
            lastTrackRows = lastTrackRows,
            lastPlaying = lastPlaying,
            titles = titles,
            files = files,
            exts = exts,
            folders = folders,
            paths = paths,
            lengths = lengths,
            lengthPresent = lengthPresent,
            peaks = peaks,
            places = places,
            placePresent = placePresent,
            totals = totals,
            totalPresent = totalPresent,
            selectionEnd = selectionEnd,
            focused = focused,
        ) ?: TemplateSnapshot()
    }

    /** Evaluates a track rows template over a batch and returns trimmed lines, empty where no line shows. */
    fun rowLines(
        template: String,
        paths: Array<String>,
        folders: Array<String>,
        lengths: DoubleArray,
        lengthPresent: ByteArray,
        peakDbtps: DoubleArray,
        peakPresent: ByteArray,
        peakExact: ByteArray,
        unplayable: ByteArray,
    ): Array<String> {
        callCount += 1
        return NativeBridge.nativeTemplateRowLines(
            template = template,
            paths = paths,
            folders = folders,
            lengths = lengths,
            lengthPresent = lengthPresent,
            peakDbtps = peakDbtps,
            peakPresent = peakPresent,
            peakExact = peakExact,
            unplayable = unplayable,
        ) ?: Array(paths.size) { "" }
    }

    /** Tells whether a caret offset sits inside one of a template's formulas. */
    fun insideFormula(text: String, caret: Int): Boolean {
        callCount += 1
        return NativeBridge.nativeTemplateInsideFormula(text = text, caret = caret)
    }

    /** Evaluates one template over one track's fields and returns `S` plus its shown text, or `R` when refused. */
    fun evaluate(
        template: String,
        playing: Boolean,
        fields: TrackFields,
        placeInFolder: Int?,
        tracksInFolder: Int?,
    ): String {
        callCount += 1
        return NativeBridge.nativeTemplateEvaluate(
            template = template,
            playing = playing,
            title = fields.title,
            file = fields.file,
            ext = fields.ext,
            folder = fields.folder,
            path = fields.path,
            lengthPresent = fields.len != null,
            length = fields.len ?: 0.0,
            peakPresent = fields.peak != null,
            peak = fields.peak.orEmpty(),
            placePresent = placeInFolder != null,
            place = placeInFolder ?: 0,
            totalPresent = tracksInFolder != null,
            total = tracksInFolder ?: 0,
        ) ?: "R"
    }
}
//endregion
