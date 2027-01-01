// The songs one sweep measures, with whether they are a whole look: a held list is whole only when a complete look
// confirmed it at the folder's mark, or its own finished walk at that mark brought just these rows.

// What:     `package dev.monochromatic.musicplayer` places this beside the list chooser that answers it.
// Why:      `SweepList`, the list chooser and `prepareSweep` share the app's one namespace.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `SweepList` pairs the songs a sweep measures with whether they are a whole look.
// Why:      a held list is whole only when a complete look confirmed it at the folder's mark.
//
// In TS you'd write (pseudocode):
// ```ts
// type SweepList = { readonly tracks: readonly Track[]; readonly complete: boolean };
// ```
/** The songs one sweep measures, with whether they are a whole look. */
internal class SweepList(
    // What:     `List<Track>` is a read-only list whose entries are made only when read.
    // Why:      the app's packed list is read through a view that keeps no row objects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly tracks: readonly Track[];
    // ```
    /** Songs to measure, in path order. */
    val tracks: List<Track>,
    // What:     `Boolean` is true or false; here true only for a whole look.
    // Why:      registers views and records the folder's mark only on a whole look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly complete: boolean;
    // ```
    /** Whether the list is a whole look of the source. */
    val complete: Boolean,
)
