// Sorts lists by the same ICU4X root-order keys Search uses, with a caller's tie-breaker for equal primary keys.

// What:     `package ...core` places the sorting helper beside the folder index and page layout that use it.
// Why:      Subfolder headings and letter headings sort by the shared root-order keys without a second collator.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.search.folderOrderKeys` brings the generated one-call sort key
//           function.
// Why:      A whole group crosses the boundary once, so subfolder and letter headings sort with Search's keys.
//
// In TS you'd write (pseudocode):
// ```ts
// import { folderOrderKeys } from "./search";
// ```
import dev.monochromatic.musicplayer.search.folderOrderKeys

// What:     `internal fun List<String>.inRootOrder(tie: Comparator<String>)` sorts this list by the shared
//           root-order keys and leaves equal primary keys to `tie`.
// Why:      The folder rail and folder index share Search's primary order while each keeps its own tie-breaker.
//
// In TS you'd write (pseudocode):
// ```ts
// function inRootOrder(names: string[], tie: (a: string, b: string) => number): string[] { /* sort by key */ }
// ```
/** Sorts a group by the same primary keys as Search, leaving ties to the caller. */
internal fun List<String>.inRootOrder(tie: Comparator<String>): List<String> {
    // A single entry has no neighbour to compare. Skip the native call for those groups and empty ones.
    if (size <= 1) return this
    /** A batch crosses JNI once. Each returned character represents one unsigned byte of a key. */
    val keys: List<String> = folderOrderKeys(this)
    // What:     Sort the positions by their corresponding keys, then map them back to names.
    // Why:      Reading keys by position avoids recomputing them on each comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...names.keys()].sort((a, b) => compare(keys[a], keys[b]) || tie(names[a], names[b])).map(i => names[i]);
    // ```
    return indices.sortedWith { left, right ->
        /** Primary comparison ignores case and accents. */
        val primary = keys[left].compareTo(keys[right])
        if (primary != 0) primary else tie.compare(this[left], this[right])
    }.map { position -> this[position] }
}
