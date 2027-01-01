// The four text sizes of the Text size setting: their defaults, limits, step and reset rules, summary words and the
// stored keys they share with the desktop app. No Android imports, so the JVM tests cover every combination.

// What:     `package dev.monochromatic.musicplayer.core` places these rules beside the other platform-independent
//           decisions.
// Why:      The Settings row, the generated Text size page and the session store all read the same limits and names.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `const val MIN_TEXT_SIZE_SP: Int = 10` is the smallest size a stepper reaches.
// Why:      The generated page's TextSize global has the same minimum, and a typed or stepped size stops there.
//
// In TS you'd write (pseudocode):
// ```ts
// const MIN_TEXT_SIZE_SP = 10;
// ```
/** Smallest size a Text size stepper allows, in sp at 100 percent text scale. */
const val MIN_TEXT_SIZE_SP: Int = 10

// What:     `const val MAX_TEXT_SIZE_SP: Int = 32` is the largest size a stepper reaches.
// Why:      The generated page's TextSize global has the same maximum, and a typed or stepped size stops there.
//
// In TS you'd write (pseudocode):
// ```ts
// const MAX_TEXT_SIZE_SP = 32;
// ```
/** Largest size a Text size stepper allows, in sp at 100 percent text scale. */
const val MAX_TEXT_SIZE_SP: Int = 32

// What:     `const val TEXT_SIZE_TITLE: String = "Text size"` is the Settings row and page title.
// Why:      The row, the page pane title and the tests name one string.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEXT_SIZE_TITLE = "Text size";
// ```
/** Title of the Settings row and of the Text size page. */
const val TEXT_SIZE_TITLE: String = "Text size"

/** Spoken name of the Back target of the Text size page. */
const val TEXT_SIZE_BACK_DESCRIPTION: String = "Back to Settings"

// What:     `enum class TextSizeElement` is the four texts that have a size of their own, in page row order.
// Why:      The generated page reports a row index, and the stored keys and labels follow the same order.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEXT_SIZE_ELEMENTS = ["PANE_TITLE", "GROUP_HEADING", "FOLDER_NAME", "TRACK_TITLE"];
// ```
/** One of the four kinds of text whose size the person can set. */
enum class TextSizeElement(
    /** Label of the page row and of the Settings summary. */
    val label: String,
    /** Key the settings preference file stores the size under, shared with the desktop session file. */
    val key: String,
    /** Size the kind draws at until the person changes it, in sp at 100 percent. */
    val defaultSp: Int,
) {
    /** The titles of the left and right panes. */
    PANE_TITLE(
        label = "Pane titles",
        key = "text_size_pane_title_px",
        defaultSp = 22,
    ),

    /** The letter that heads a group of folder names in the picker. */
    GROUP_HEADING(
        label = "Group heading letter",
        key = "text_size_group_heading_px",
        defaultSp = 22,
    ),

    /** The folder names in the picker. */
    FOLDER_NAME(
        label = "Folder names",
        key = "text_size_folder_name_px",
        defaultSp = 16,
    ),

    /** The track titles in the track list. */
    TRACK_TITLE(
        label = "Track titles",
        key = "text_size_track_title_px",
        defaultSp = 16,
    ),
    ;

    /** Maps a generated page's row index to its element. */
    companion object {
        // What:     `fun fromIndex(index)` maps a generated page row index to its element.
        // Why:      The page callback reports a whole number; an index outside the four names no row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fromIndex = (index: number) => TEXT_SIZE_ELEMENTS[index];
        // ```
        /** Returns the element at row [index], or null when no row has that index. */
        fun fromIndex(index: Int): TextSizeElement? = entries.getOrNull(index)
    }
}

// What:     `data class TextSizes` holds one whole size in sp for each of the four texts.
// Why:      One immutable value is saved whole and compared as a whole by the Reset row and the Settings summary.
//
// In TS you'd write (pseudocode):
// ```ts
// type TextSizes = { paneTitleSp: number; groupHeadingSp: number; folderNameSp: number; trackTitleSp: number };
// ```
/** The four text sizes in sp at 100 percent text scale, always inside the page limits. */
data class TextSizes(
    /** Size of the pane titles. */
    val paneTitleSp: Int,
    /** Size of the group heading letter. */
    val groupHeadingSp: Int,
    /** Size of the folder names. */
    val folderNameSp: Int,
    /** Size of the track titles. */
    val trackTitleSp: Int,
) {
    /** Holds the four sizes before any change and the limits' defaults. */
    companion object {
        // What:     `val Default` is the four sizes the Android app drew before the setting existed.
        // Why:      A fresh install changes no screen until the person moves a stepper, and Reset returns here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const Default = { paneTitleSp: 22, groupHeadingSp: 22, folderNameSp: 16, trackTitleSp: 16 };
        // ```
        /** The sizes before the person changes any of them. */
        val Default = TextSizes(
            paneTitleSp = TextSizeElement.PANE_TITLE.defaultSp,
            groupHeadingSp = TextSizeElement.GROUP_HEADING.defaultSp,
            folderNameSp = TextSizeElement.FOLDER_NAME.defaultSp,
            trackTitleSp = TextSizeElement.TRACK_TITLE.defaultSp,
        )
    }

    // What:     `fun get(element)` reads the size of one of the four texts.
    // Why:      The page and the Settings summary ask by element rather than by field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const get = (element: TextSizeElement) => sizes[element];
    // ```
    /** Returns the size of [element] in sp. */
    fun get(element: TextSizeElement): Int = when (element) {
        TextSizeElement.PANE_TITLE -> paneTitleSp
        TextSizeElement.GROUP_HEADING -> groupHeadingSp
        TextSizeElement.FOLDER_NAME -> folderNameSp
        TextSizeElement.TRACK_TITLE -> trackTitleSp
    }

    // What:     `fun with(element, sp)` returns these sizes with [element] held inside the limits.
    // Why:      A typed number outside 10 to 32 becomes the nearest allowed size, never an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const with = (sizes, element, sp) => ({ ...sizes, [element]: clamp(sp, 10, 32) });
    // ```
    /** Returns these sizes with [element] set to [sp], clamped to the page limits. */
    fun with(element: TextSizeElement, sp: Int): TextSizes {
        /** The requested size held inside the page limits. */
        val held: Int = sp.coerceIn(MIN_TEXT_SIZE_SP, MAX_TEXT_SIZE_SP)
        return when (element) {
            TextSizeElement.PANE_TITLE -> copy(paneTitleSp = held)
            TextSizeElement.GROUP_HEADING -> copy(groupHeadingSp = held)
            TextSizeElement.FOLDER_NAME -> copy(folderNameSp = held)
            TextSizeElement.TRACK_TITLE -> copy(trackTitleSp = held)
        }
    }

    // What:     `fun stepped(element, delta)` moves one size by [delta] sp and stops at the limits.
    // Why:      A minus or plus press changes a size by one, and a press past an end changes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepped = (sizes, element, delta) => sizes.with(element, sizes.get(element) + delta);
    // ```
    /** Returns these sizes with [element] moved by [delta] sp, clamped to the page limits. */
    fun stepped(element: TextSizeElement, delta: Int): TextSizes = with(element, get(element) + delta)

    // What:     `fun isDefault()` says whether every size is at its default.
    // Why:      The Reset row is disabled while all four are default and its supporting line says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isDefault = (sizes) => sizes === Default;
    // ```
    /** Whether all four sizes equal [Default]. */
    fun isDefault(): Boolean = this == Default
}

// What:     `fun textSizeSummary(sizes)` words the Settings row's second line.
// Why:      The row says Default sizes or Custom sizes and follows every change in the page (D146).
//
// In TS you'd write (pseudocode):
// ```ts
// const textSizeSummary = (sizes) => sizes.isDefault() ? "Default sizes" : "Custom sizes";
// ```
/** Returns "Default sizes" while all four are default and "Custom sizes" otherwise. */
fun textSizeSummary(sizes: TextSizes): String =
    if (sizes.isDefault()) "Default sizes" else "Custom sizes"

// What:     `fun textSizeSpokenSummary(sizes)` names every text and its size for assistive technology.
// Why:      The Settings row's spoken description names each text and its size (D146).
//
// In TS you'd write (pseudocode):
// ```ts
// const textSizeSpokenSummary = (sizes) => TEXT_SIZE_ELEMENTS.map((e) => `${e.label} ${sizes.get(e)} sp`).join(", ");
// ```
/** Returns one sentence fragment per text naming its label and size, separated by commas. */
fun textSizeSpokenSummary(sizes: TextSizes): String =
    TextSizeElement.entries.joinToString(separator = ", ") { element ->
        "${element.label} ${sizes.get(element)} sp"
    }

// What:     `fun storedTextSizeOr(element, raw)` reads one stored preference value as a size in sp.
// Why:      A missing key is today's default with no warning; a value outside the limits or of another type uses the
//           default of that text alone, never costing the other three sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// function storedTextSizeOr(element: TextSizeElement, raw: unknown): number {
//   if (raw === undefined || raw === null) return element.defaultSp;
//   if (typeof raw !== "number" || !Number.isInteger(raw) || raw < 10 || raw > 32) return element.defaultSp;
//   return raw;
// }
// ```
/** Returns [raw] as a size in sp when it is a whole number inside the limits, else [element]'s default. */
fun storedTextSizeOr(element: TextSizeElement, raw: Any?): Int {
    /** Whole stored number, or null when the value is absent or of another type. */
    val number: Int? = raw as? Int
    if (raw == null) {
        return element.defaultSp
    }
    if (number == null || number < MIN_TEXT_SIZE_SP || number > MAX_TEXT_SIZE_SP) {
        return element.defaultSp
    }
    return number
}

// What:     `fun storedTextSizeIsReadable(raw)` tells a missing value from a corrupt one.
// Why:      A corrupt stored number logs a warning naming the key and value; a missing one logs nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// const storedTextSizeIsReadable = (raw: unknown) =>
//   raw === undefined || raw === null || (Number.isInteger(raw) && raw >= 10 && raw <= 32);
// ```
/** Whether [raw] is missing or is a whole size inside the limits. */
fun storedTextSizeIsReadable(raw: Any?): Boolean {
    if (raw == null) {
        return true
    }
    /** Whole stored number, or null when the value has another type. */
    val number: Int? = raw as? Int
    return number != null && number in MIN_TEXT_SIZE_SP..MAX_TEXT_SIZE_SP
}
