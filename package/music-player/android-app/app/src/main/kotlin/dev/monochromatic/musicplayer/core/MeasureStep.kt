// One step of the page measure refresh: the songs one sweep report concerns, or none when it concerns any page.

// What:     `package ...core` places the step beside the page measure refresh it names the songs for.
// Why:      The scheduler merges steps from this package, and the sweep progress builds them from the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal data class MeasureStep(...)` names the songs one sweep report is about.
// Why:      A pass checks whether one of them stands on the shown page before reading it, so a measured song of
//           another page costs no read.
//
// In TS you'd write (pseudocode):
// ```ts
// type MeasureStep = { readonly songs: readonly string[] };
// ```
/**
 * One step of the page measure refresh.
 *
 * @param songs track URIs whose measures changed; empty when the step names no song, which counts as any
 */
internal data class MeasureStep(
    /** URIs of the songs whose measures changed, or empty when the step names no song. */
    val songs: Collection<String> = emptySet(),
) {
    /** Whether this step names no song, so it counts as any page. */
    val namesNoSongs: Boolean get() = songs.isEmpty()
}

/**
 * Merges [older] and [newer] into one step while a pass runs.
 *
 * @param older step waiting before
 * @param newer step that arrived later
 * @return step naming the union of their songs, or a step naming no song when either names none
 */
internal fun mergeMeasureSteps(older: MeasureStep, newer: MeasureStep): MeasureStep {
    if (older.songs.isEmpty() || newer.songs.isEmpty()) {
        return MeasureStep()
    }
    /** Songs named by both steps, in the order first seen. */
    val merged: LinkedHashSet<String> = LinkedHashSet(older.songs.size + newer.songs.size)
    merged.addAll(older.songs)
    merged.addAll(newer.songs)
    return MeasureStep(merged)
}
