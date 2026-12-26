// Shared invented track-list entries for the core tests and the root folder-scroll test.

// What:     `package dev.monochromatic.musicplayer.core` places this fixture beside the track-list rules it serves.
// Why:      The row and header entry types are declared in this package, and the root test imports these helpers.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal fun row(...)` builds one track row entry of a track-list page.
// Why:      Every scroll and page-identity test needs the same row shape, with one owner for a changed shape.
//
// In TS you'd write (pseudocode):
// ```ts
// const row = (index: number, current = false, supportingLine: string | null = null, title = `Track ${index}`) =>
//   ({ kind: "row", row: { indexInLibrary: index, current, supportingLine, title } });
// ```
/**
 * Builds one track row entry with the given library index, playing flag, supporting line and title.
 *
 * @param index library index of the track
 * @param current whether the row is flagged as the playing row
 * @param supportingLine optional second line shown under the title
 * @param title title shown on the row
 * @return a row entry carrying those fields
 */
internal fun row(
    index: Int,
    current: Boolean = false,
    supportingLine: String? = null,
    title: String = "Track $index",
): TrackListEntry = TrackListEntry.RowEntry(
    TrackRowModel(
        indexInLibrary = index,
        title = title,
        supportingLine = supportingLine,
        isCurrent = current,
    ),
)

// What:     `internal fun header(name: String)` builds one subfolder header entry.
// Why:      Cases need a header that shifts the positions of the rows below it, with the same shape everywhere.
//
// In TS you'd write (pseudocode):
// ```ts
// const header = (name: string): TrackListEntry => ({ kind: "header", name, trackCount: 1 });
// ```
/**
 * Builds one subfolder header entry with the given name.
 *
 * @param name subfolder name shown on the header
 * @return a header entry for a subfolder holding one track
 */
internal fun header(name: String): TrackListEntry = TrackListEntry.HeaderEntry(name = name, trackCount = 1)
