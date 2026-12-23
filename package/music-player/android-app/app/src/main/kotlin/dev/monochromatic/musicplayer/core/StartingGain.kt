// Starting gain of a track on Android: the level a load begins at, and which track a late gain belongs to.
// Plain code with no Android types, so the host JVM checks every case without a device.

// What:     `package dev.monochromatic.musicplayer.core` places these rules beside the other pure player rules.
// Why:      The rules use no Android type, so the core layer owns them and the host test calls them directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal fun startingGain(tableGain: Float?, gainFoundWhileOpening: Float?)` returns the gain a
//           track starts at: the shared table's saved gain, else a gain resolved while its file opened, else the
//           ceiling `CEILING`.
// Why:      A start never waits for the cache and never runs at full level without a measurement; the table
//           answer wins, the answer that arrived during the open is used before the first sample, and a miss
//           starts at -1 dBTP until a late gain arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// function startingGain(tableGain: number | null, gainFoundWhileOpening: number | null): number {
//   return tableGain ?? gainFoundWhileOpening ?? CEILING;
// }
// ```
/**
 * Returns the gain a new track starts at from the table gain or an answer that arrived while the file opened.
 *
 * @param tableGain gain saved in the shared table for this track, or null on a miss
 * @param gainFoundWhileOpening gain resolved while the descriptor opened, or null when none arrived yet
 */
internal fun startingGain(
    tableGain: Float?,
    gainFoundWhileOpening: Float?,
): Float {
    // What:     `tableGain ?: gainFoundWhileOpening ?: CEILING` is a chain of two ELVIS operators. `?:` returns
    //           its left side when non-null and evaluates its right side otherwise, so the first non-null value
    //           wins and a miss on both ends at `CEILING`.
    // Why:      The saved table value is authoritative; an answer from the open saves a later change; with
    //           neither, the ceiling is the safe starting level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tableGain ?? gainFoundWhileOpening ?? CEILING;
    // ```
    return tableGain ?: gainFoundWhileOpening ?: CEILING
}

// What:     `internal fun startingGainSourceLabel(tableGain: Float?, gainFoundWhileOpening: Float?): String`
//           names where a new track's starting gain came from for the start log: `table`, `cache-while-opening`, or
//           `none`.
// Why:      The emulator check reads one line per start naming the source and the gain, and no track name; a pure
//           rule keeps the three labels identical everywhere and testable without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// function startingGainSourceLabel(tableGain: number | null, gainFoundWhileOpening: number | null): string {
//   if (tableGain !== null) return "table";
//   if (gainFoundWhileOpening !== null) return "cache-while-opening";
//   return "none";
// }
// ```
/**
 * Returns the short label naming where a starting gain came from, for the per-start log line.
 *
 * @param tableGain gain saved in the shared table for this track, or null on a miss
 * @param gainFoundWhileOpening gain resolved while the descriptor opened, or null when none arrived yet
 */
internal fun startingGainSourceLabel(
    tableGain: Float?,
    gainFoundWhileOpening: Float?,
): String {
    // What:     `if (tableGain != null) return "table"` picks the table label when the table knew the gain.
    // Why:      A table hit needs no further lookup, so the table is the start's source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (tableGain !== null) return "table";
    // ```
    if (tableGain != null) {
        return "table"
    }
    // What:     `if (gainFoundWhileOpening != null) return "cache-while-opening"` picks the opening answer's label.
    // Why:      A miss that found its saved gain in the cache before the native load started at that gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gainFoundWhileOpening !== null) return "cache-while-opening";
    // ```
    if (gainFoundWhileOpening != null) {
        return "cache-while-opening"
    }
    // What:     Return `"none"` when neither source supplied a gain.
    // Why:      The track started at the ceiling until a late gain arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return "none";
    // ```
    return "none"
}

// What:     `internal fun gainLookupNeeded(tableGain: Float?): Boolean` says whether a load still needs a cache
//           lookup or measurement because the shared table had no gain for the track.
// Why:      A track that had its gain in the table starts at that gain and asks nothing more; a miss asks the
//           cache while the file opens so an answer that arrives before the native load is used at the start.
//
// In TS you'd write (pseudocode):
// ```ts
// function gainLookupNeeded(tableGain: number | null): boolean {
//   return tableGain === null;
// }
// ```
/**
 * Says whether a load whose table gain is [tableGain] asks the cache for a gain.
 *
 * @param tableGain gain saved in the shared table for the track, or null on a miss
 */
internal fun gainLookupNeeded(tableGain: Float?): Boolean {
    // What:     `return tableGain == null` returns true only for a table miss; Kotlin's `==` compares the
    //           nullable value to null.
    // Why:      A table hit already supplies the starting gain and needs no lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tableGain === null;
    // ```
    return tableGain == null
}

// What:     `internal sealed interface GainDelivery` is the closed set of actions a resolved gain can lead to.
// Why:      A gain belongs either to the file still opening (stored as its starting gain), to the track already
//           loaded (sent through the engine's command queue), or to no current track (dropped).
//
// In TS you'd write (pseudocode):
// ```ts
// type GainDelivery =
//   | { kind: "forOpening"; gain: number }
//   | { kind: "forLoadedTrack"; gain: number }
//   | { kind: "ignore" };
// ```
/**
 * What to do with a gain answered for one load generation.
 */
internal sealed interface GainDelivery {
    // What:     `data class ForOpening(val gain: Float) : GainDelivery` is the variant carrying a gain for the
    //           load whose descriptor is still opening.
    // Why:      The load's start uses this gain as its starting gain instead of the ceiling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type ForOpening = { kind: "forOpening"; gain: number };
    // ```
    /**
     * A gain for the load whose file is still opening.
     *
     * @param gain resolved normalization gain
     */
    data class ForOpening(
        /** Resolved normalization gain for the opening load. */
        val gain: Float,
    ) : GainDelivery

    // What:     `data class ForLoadedTrack(val gain: Float) : GainDelivery` is the variant carrying a gain for
    //           the track currently loaded in the native engine.
    // Why:      The loaded track keeps its own gain, including a gain that arrives while a newer file opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type ForLoadedTrack = { kind: "forLoadedTrack"; gain: number };
    // ```
    /**
     * A gain for the track currently loaded in the native engine.
     *
     * @param gain resolved normalization gain to queue for that track
     */
    data class ForLoadedTrack(
        /** Resolved normalization gain for the loaded track. */
        val gain: Float,
    ) : GainDelivery

    // What:     `data object Ignore : GainDelivery` is the variant for a gain that belongs to no current track.
    // Why:      A failed lookup, a superseded open, or an old answer must not change any track's level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type Ignore = { kind: "ignore" };
    // ```
    /**
     * A gain that belongs to no pending or loaded track and changes nothing.
     */
    data object Ignore : GainDelivery
}

// What:     `internal fun gainDelivery(generation: Int, pendingGeneration: Int?, loadedGeneration: Int, gain:
//           Float?)` decides which track a resolved gain may reach.
// Why:      The file opening owns answers for its generation; the loaded track owns answers for its generation
//           while a newer file opens; a null lookup leaves the ceiling; every other answer is dropped so a
//           gain never reaches another track.
//
// In TS you'd write (pseudocode):
// ```ts
// function gainDelivery(generation, pendingGeneration, loadedGeneration, gain): GainDelivery {
//   if (gain === null) return { kind: "ignore" };
//   if (generation === pendingGeneration) return { kind: "forOpening", gain };
//   if (generation === loadedGeneration) return { kind: "forLoadedTrack", gain };
//   return { kind: "ignore" };
// }
// ```
/**
 * Decides where a resolved gain for [generation] goes, or that it changes nothing.
 *
 * @param generation load generation the gain was resolved for
 * @param pendingGeneration generation of the load still opening, or null when no open is pending
 * @param loadedGeneration generation of the track currently loaded in the engine, or zero when none loaded
 * @param gain resolved gain, or null when the lookup could not run
 */
internal fun gainDelivery(
    generation: Int,
    pendingGeneration: Int?,
    loadedGeneration: Int,
    gain: Float?,
): GainDelivery {
    // What:     `if (gain == null) { return GainDelivery.Ignore }` treats a lookup that could not run as
    //           "change nothing". Kotlin's `== null` checks the null case of the nullable `Float?`.
    // Why:      The track already started at the ceiling, so a failed lookup leaves it there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gain === null) return { kind: "ignore" };
    // ```
    if (gain == null) {
        return GainDelivery.Ignore
    }
    // What:     `if (generation == pendingGeneration) { return GainDelivery.ForOpening(gain) }` matches the
    //           answer to the file still opening, whose starting gain it becomes.
    // Why:      The answer arrives before the native load, so no late queue command is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (generation === pendingGeneration) return { kind: "forOpening", gain };
    // ```
    if (generation == pendingGeneration) {
        return GainDelivery.ForOpening(gain)
    }
    // What:     `if (generation == loadedGeneration) { return GainDelivery.ForLoadedTrack(gain) }` matches the
    //           answer to the track the native engine still holds.
    // Why:      That track keeps its own gain even while another file opens, and a newer load overwrites it
    //           with its own starting gain in queue order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (generation === loadedGeneration) return { kind: "forLoadedTrack", gain };
    // ```
    if (generation == loadedGeneration) {
        return GainDelivery.ForLoadedTrack(gain)
    }
    // What:     `return GainDelivery.Ignore` drops an answer whose generation is neither the pending one nor the
    //           loaded one.
    // Why:      A replaced first tap or a load that already failed cannot change the current track's level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "ignore" };
    // ```
    return GainDelivery.Ignore
}
