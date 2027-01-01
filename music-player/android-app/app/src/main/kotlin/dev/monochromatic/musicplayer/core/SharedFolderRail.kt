// The folder rail's sections, cells and accented-Latin folding come from the shared `folder-rail` crate through its
// UniFFI bindings. This file only binds the generated rail records to the folder names Android already holds; it
// carries no copy of the rail rule.

// What:     `package ...core` places the rail binding beside the folder rows and pagination that use it.
// Why:      The picker and the loose-track letter pages share the same generated rail types.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.rail.RailCellIndices` brings the generated cell record whose names
//           are positions in the input list.
// Why:      The generated bindings keep no second copy of every folder name; the positions point back at the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RailCellIndices } from "dev.monochromatic.musicplayer.rail";
// ```
import dev.monochromatic.musicplayer.rail.RailCellIndices

// What:     `import dev.monochromatic.musicplayer.rail.RailSectionIndices` brings the generated section record.
// Why:      Each generated section carries its script, heading label and cells in rail order.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RailSectionIndices } from "dev.monochromatic.musicplayer.rail";
// ```
import dev.monochromatic.musicplayer.rail.RailSectionIndices

// What:     `import dev.monochromatic.musicplayer.rail.foldedLatinInitial as sharedFoldedLatinInitial` brings the
//           crate's accented-Latin folding call.
// Why:      The rail and loose-track letter pages use the crate's one rule, with no Kotlin copy to drift.
//
// In TS you'd write (pseudocode):
// ```ts
// import { foldedLatinInitial as sharedFoldedLatinInitial } from "dev.monochromatic.musicplayer.rail";
// ```
import dev.monochromatic.musicplayer.rail.foldedLatinInitial as sharedFoldedLatinInitial

// What:     `import dev.monochromatic.musicplayer.rail.railIndicesForInitials` brings the one-call rail builder that
//           takes one leading character per folder name packed into a string.
// Why:      A long folder list crosses the boundary once without copying every name, and the crate still picks each
//           script and cell label.
//
// In TS you'd write (pseudocode):
// ```ts
// import { railIndicesForInitials } from "dev.monochromatic.musicplayer.rail";
// ```
import dev.monochromatic.musicplayer.rail.railIndicesForInitials

// What:     `typealias RailScript` names the generated enum in the core package.
// Why:      Existing core callers keep importing `RailScript` while the enum itself stays owned by the crate.
//
// In TS you'd write (pseudocode):
// ```ts
// export type RailScript = import("dev.monochromatic.musicplayer.rail").RailScript;
// ```
/** Name of the shared folder-rail crate's writing-system enum inside the core package. */
typealias RailScript = dev.monochromatic.musicplayer.rail.RailScript

// What:     `data class RailCell(val key, val label, val names)` is one rail button and the folder names it leads to.
// Why:      The picker needs a stable key, a glyph to show and its names in library order.
//
// In TS you'd write (pseudocode):
// ```ts
// type RailCell = { key: string; label: string; names: string[] };
// ```
/** One button of the letter strip with the folders it leads to. */
data class RailCell(
    /** Unique key made from the script id and the label. */
    val key: String,
    /** Glyph shown on the rail button. */
    val label: String,
    /** Folder names in library order that fall into this cell. */
    val names: List<String>,
)

// What:     `private class RailCellNames` is a read-only `List<String>` view over the caller's names and one cell's
//           positions.
// Why:      Building a new list of 10,000 name references per rail costs time and memory;
//           reading a name through its stored position keeps one list of references and no copy.
//
// In TS you'd write (pseudocode):
// ```ts
// class RailCellNames extends AbstractList<string> {
//   constructor(source: string[], positions: number[]) { super(); this.source = source; this.positions = positions; }
//   get size() { return this.positions.length; }
//   get(index: number) { return this.source[this.positions[index]]; }
// }
// ```
/** A read-only view of one rail cell's names over the caller's complete folder list. */
private class RailCellNames(
    /** The caller's complete folder name list. */
    private val source: List<String>,
    /** Positions in [source] of this cell's names, in library order, four little-endian bytes each. */
    private val positions: ByteArray,
) : java.util.AbstractList<String>() {
    /** Number of folder names in this cell. */
    override val size: Int get() = positions.size / 4

    /** Returns the folder name at [index] of this cell. */
    override fun get(index: Int): String {
        /** Byte offset of this name's four-byte position. */
        val at: Int = index * 4
        /** Position in [source] decoded from the four little-endian bytes. */
        val position: Int = (positions[at].toInt() and 0xFF) or
            ((positions[at + 1].toInt() and 0xFF) shl 8) or
            ((positions[at + 2].toInt() and 0xFF) shl 16) or
            ((positions[at + 3].toInt() and 0xFF) shl 24)
        return source[position]
    }
}

// What:     `data class RailSection(val script, val label, val cells)` is one writing-system section of the rail.
// Why:      Sections are separated by a hairline in the rail, so each carries its own heading and cells.
//
// In TS you'd write (pseudocode):
// ```ts
// type RailSection = { script: RailScript; label: string; cells: RailCell[] };
// ```
/** The part of the letter strip that belongs to one writing system. */
data class RailSection(
    /** Writing system this section represents. */
    val script: RailScript,
    /** Glyph shown as the section label. */
    val label: String,
    /** Cells of this section, sorted by label. */
    val cells: List<RailCell>,
)

// What:     `HALVES_OF_CHARACTERS` is the range of the numbers Kotlin uses for the two halves of an emoji or another
//           character that does not fit into one `Char` (surrogates).
// Why:      A half alone is no character: the bridge to Rust refuses it and the app ends.
//
// In TS you'd write (pseudocode):
// ```ts
// const isHalf = (codePoint: number) => codePoint >= 0xD800 && codePoint <= 0xDFFF;
// ```
/** The numbers of the halves that two `Char`s make one character from. */
private val HALVES_OF_CHARACTERS: IntRange = Char.MIN_SURROGATE.code..Char.MAX_SURROGATE.code

// What:     `NO_SUCH_CHARACTER` is U+FFFD, the sign programs show in place of text they cannot read.
// Why:      It keeps the place of a broken first character, so the positions of all later folders stay right.
//
// In TS you'd write (pseudocode):
// ```ts
// const NO_SUCH_CHARACTER = "\uFFFD".codePointAt(0);
// ```
/** Stands for half a character at the start of a folder name. */
private const val NO_SUCH_CHARACTER: Int = '\uFFFD'.code

// What:     `fun textRustCanHold(text: String): String` returns [text] with every unpaired surrogate replaced by
//           U+FFFD, the sign programs show for a character they cannot read.
// Why:      Rust text cannot hold half a character, and handing one across the UniFFI bridge ended the app; the
//           replacement keeps every complete character and the string's length in characters.
//
// In TS you'd write (pseudocode):
// ```ts
// function textRustCanHold(text: string): string {
//   let out = "";
//   for (const char of text) out += char === "\uFFFD" && isLoneHalf(char) ? "\uFFFD" : char.toWellFormed();
//   return out;
// }
// ```
/** Returns [text] with each half of a character that has no other half replaced by U+FFFD. */
internal fun textRustCanHold(text: String): String {
    /**
     * What:     `StringBuilder(text.length)` reserves one UTF-16 unit per input unit; it appends only when needed.
     * Why:      names without a broken character return the very same string and allocate nothing.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let out: string[] | null = null;
     * ```
     */
    var out: StringBuilder? = null
    /**
     * What:     `var at = 0` walks the string one UTF-16 unit at a time so a surrogate pair stays together.
     * Why:      a high half followed by its low half is one whole character and must survive untouched.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let at = 0;
     * ```
     */
    var at = 0
    while (at < text.length) {
        /**
         * What:     `val unit: Char = text[at]` reads the current UTF-16 unit.
         * Why:      only a surrogate half may need replacing.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const unit = text[at];
         * ```
         */
        val unit: Char = text[at]
        if (unit.isHighSurrogate() && at + 1 < text.length && text[at + 1].isLowSurrogate()) {
            out?.append(unit)?.append(text[at + 1])
            at += 2
            continue
        }
        if (unit.isSurrogate()) {
            if (out == null) {
                out = StringBuilder(text.length)
                out.append(text, 0, at)
            }
            out.append('\uFFFD')
        } else {
            out?.append(unit)
        }
        at += 1
    }
    return out?.toString() ?: text
}

// What:     `fun railFor(names: List<String>): List<RailSection>` binds the shared rail's positions to the caller's
//           names.
// Why:      The crate owns every grouping, label and order; this maps each cell's positions to references to the
//           names the caller already holds, so no second copy of the name strings stays in memory.
//
// In TS you'd write (pseudocode):
// ```ts
// const railFor = (names: string[]): RailSection[] => {
//   const initials = names.map((name) => name === "" ? "\0" : [...name][0].toWellFormed()).join("");
//   return railIndicesForInitials(initials).map((section) => ({
//     script: section.script,
//     label: section.label,
//     cells: section.cells.map((cell) => ({
//       key: cell.key,
//       label: cell.label,
//       names: cell.nameIndices.map((position) => names[position]),
//     })),
//   }));
// };
// ```
/** Builds the folder picker rail for a list of folder names, one section per writing system present. */
fun railFor(names: List<String>): List<RailSection> {
    /** One leading Unicode scalar per folder name, packed in input order for the one boundary call. */
    val initials = StringBuilder(names.size)
    for (name in names) {
        if (name.isEmpty()) {
            initials.append('\u0000')
        } else {
            // What:     `name.codePointAt(0)` reads the first whole character: both halves of an emoji as one number,
            //           or the lone half when its other half is missing.
            // Why:      Rust text holds no lone half, and the answer counts characters, so each name hands over exactly
            //           one: a lone half becomes the sign for "no such character", which stands under `#`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // initials += String.fromCodePoint(name.codePointAt(0)).toWellFormed();
            // ```
            /** The name's first character, or half of one when the name was cut there. */
            val first: Int = name.codePointAt(0)
            initials.appendCodePoint(if (first in HALVES_OF_CHARACTERS) NO_SUCH_CHARACTER else first)
        }
    }
    /** Generated sections whose cells name their members by positions in [names]. */
    val sections: List<RailSectionIndices> = railIndicesForInitials(initials.toString())
    return sections.map { section ->
        /** Generated cells of this section, in rail order. */
        val cells: List<RailCellIndices> = section.cells
        RailSection(
            script = section.script,
            label = section.label,
            cells = cells.map { cell ->
                /** Where the names of this cell stand in [names], in library order, four little-endian bytes each. */
                val positions: ByteArray = cell.nameIndices
                RailCell(
                    key = cell.key,
                    label = cell.label,
                    names = RailCellNames(source = names, positions = positions),
                )
            },
        )
    }
}

// What:     `foldedInitialBases` caches one folding answer per leading character that is not a plain ASCII letter.
// Why:      The rail and loose-track pages ask about every name, and the crate call crosses the boundary;
//           the answer depends only on the first character, so each distinct accented character crosses once.
//
// In TS you'd write (pseudocode):
// ```ts
// const foldedInitialBases = new Map<string, string>();
// ```
/** Leading characters already asked of the shared folding rule; an empty answer stands for "no plain base". */
private val foldedInitialBases = java.util.concurrent.ConcurrentHashMap<Char, String>()

// What:     `fun foldedLatinBase(first: Char): Char?` returns the plain Latin base letter of one leading character,
//           keeping its case, or null when it has none.
// Why:      Pagination's loose-track pages call the crate's folding rule through this one cache instead of keeping a
//           Kotlin copy of the accented-letter table.
//
// In TS you'd write (pseudocode):
// ```ts
// function foldedLatinBase(first: string): string | null {
//   if (/[A-Za-z]/.test(first)) return first;
//   const cached = foldedInitialBases.get(first);
//   if (cached !== undefined) return cached === "" ? null : cached;
//   const base = sharedFoldedLatinInitial(first) ?? "";
//   foldedInitialBases.set(first, base);
//   return base === "" ? null : base;
// }
// ```
/** Maps one leading character to its plain Latin base letter, keeping its case, or null when it has none. */
internal fun foldedLatinBase(first: Char): Char? {
    // What:     `first in 'A'..'Z' || first in 'a'..'z'` recognizes a plain ASCII letter.
    // Why:      The shared rule answers a plain A to Z or a to z letter with itself, so no boundary call is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (/[A-Za-z]/.test(first)) return first;
    // ```
    if (first in 'A'..'Z' || first in 'a'..'z') {
        return first
    }
    // What:     `first.isSurrogate()` asks whether this `Char` is only half of a character, as in an emoji.
    // Why:      A song called "😀 song.mp3" arrives here with the first half of its emoji. No such character has a
    //           plain Latin letter, and Rust text cannot hold a half, so asking the shared rule would end the app.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!first.isWellFormed()) return null;
    // ```
    if (first.isSurrogate()) {
        return null
    }
    /** Answer already recorded for this leading character, or null before the first ask. */
    val cached: String? = foldedInitialBases[first]
    if (cached != null) {
        return cached.firstOrNull()
    }
    /** Plain base letter text returned by the shared rule, or null when the character has no plain base. */
    val answer: String? = sharedFoldedLatinInitial(first.toString())
    foldedInitialBases[first] = answer.orEmpty()
    return answer?.firstOrNull()
}
