// Remembers the media index mark of the last complete look at the chosen folder, so a background run whose mark still
// matches lists nothing, opens no peak cache and opens no music file.

// What:     `package dev.monochromatic.musicplayer.core` places the value beside the other pure analysis rules.
// Why:      the comparison has no Android types, so host tests reach it without Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `data class SweepLook(folderKey, version, generation)` is the folder and media index mark of one complete
//           look. The siblings a reader might expect are a bare `MediaStoreMark` or a map from folder keys to marks;
//           one record fits the single chosen folder the app keeps.
// Why:      storing the folder key with the mark makes a newly chosen folder differ even when its version and
//           generation equal the old folder's.
//
// In TS you'd write (pseudocode):
// ```ts
// type SweepLook = { readonly folderKey: string; readonly version: string; readonly generation: number };
// ```
/** The folder identity and media index mark of the last complete library look. */
data class SweepLook(
    /** Text of the granted folder tree URI the look covered. */
    val folderKey: String,
    /** Media index version text of the folder's volume when the look started. */
    val version: String,
    /** Media index generation number of the folder's volume when the look started. */
    val generation: Long,
)

// What:     `fun lookIsCurrent(last, folderKey, mark)` answers whether a stored look already covers this folder and
//           media index mark.
// Why:      the background run returns without listing when it does, and lists the media index when it does not.
//
// In TS you'd write (pseudocode):
// ```ts
// const lookIsCurrent = (last: SweepLook | null, folderKey: string, mark: MediaStoreMark): boolean =>
//   last !== null && last.folderKey === folderKey && last.version === mark.version
//   && last.generation === mark.generation;
// ```
/**
 * Answers whether [last] was recorded for [folderKey] at exactly [mark], so the background run has nothing to check.
 *
 * @param last stored look, or null when no complete look was recorded
 * @param folderKey text of the granted folder tree URI
 * @param mark media index version and generation read now
 */
fun lookIsCurrent(last: SweepLook?, folderKey: String, mark: MediaStoreMark): Boolean =
    last != null && last.folderKey == folderKey && last.version == mark.version && last.generation == mark.generation
