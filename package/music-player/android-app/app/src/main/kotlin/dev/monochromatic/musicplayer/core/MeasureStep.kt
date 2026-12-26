// One step of the page measure refresh: the songs one sweep report concerns, or none when it concerns any page.

// What:     `package ...core` places the step beside the page measure refresh it names the songs for.
// Why:      The sweep progress builds it in the app package, and the refresh in this package reads it.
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
