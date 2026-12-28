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

// What:     `internal fun knownStartingGain(tableGain, savedGain, gainFoundWhileOpening)` returns the gain the track
//           is known to have: the shared table's saved gain, else the saved session's gain, else a gain resolved
//           while its file opened, or null when no source knew one.
// Why:      The gain a track is saved with must be one that was known, never the unknown-level start a tracker
//           played at because it was unmeasured; a nullable answer tells "known" from "started at the unknown level by
//           default".
//
// In TS you'd write (pseudocode):
// ```ts
// function knownStartingGain(
//   tableGain: number | null,
//   savedGain: number | null,
//   gainFoundWhileOpening: number | null,
// ): number | null {
//   return tableGain ?? savedGain ?? gainFoundWhileOpening;
// }
// ```
/**
 * Returns the gain a track is known to have from its three sources, or null when no source knew one.
 *
 * @param tableGain gain saved in the shared table for this track, or null on a miss
 * @param savedGain gain the saved session sealed with this track's address, or null when the session held none
 * @param gainFoundWhileOpening gain resolved while the descriptor opened, or null when none arrived yet
 */
internal fun knownStartingGain(
    tableGain: Float?,
    savedGain: Float? = null,
    gainFoundWhileOpening: Float? = null,
): Float? {
    // What:     `tableGain ?: savedGain ?: gainFoundWhileOpening` is a chain of two ELVIS operators. `?:` returns
    //           its left side when non-null and evaluates its right side otherwise, so the first known gain wins and
    //           a miss on all three yields null.
    // Why:      The fresh table value is authoritative, the saved session carries the last known gain, an answer
    //           from the open saves a later change, and null keeps an unmeasured start out of the saved session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tableGain ?? savedGain ?? gainFoundWhileOpening;
    // ```
    return tableGain ?: savedGain ?: gainFoundWhileOpening
}

// What:     `internal fun startingGain(tableGain, savedGain, gainFoundWhileOpening)` returns the gain a track starts
//           at: what [knownStartingGain] found, else the unknown-level start gain `UNMEASURED_START_GAIN`.
// Why:      A start never waits for the cache and never runs at full level without a measurement; the table answer
//           wins, then the saved session's gain, then an answer that arrived during the open, and a miss starts at
//           -3 dB until a late gain arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// function startingGain(
//   tableGain: number | null,
//   savedGain: number | null,
//   gainFoundWhileOpening: number | null,
// ): number {
//   return knownStartingGain(tableGain, savedGain, gainFoundWhileOpening) ?? UNMEASURED_START_GAIN;
// }
// ```
/**
 * Returns the gain a new track starts at from the table, the saved session, or an answer that arrived while the
 * file opened.
 *
 * @param tableGain gain saved in the shared table for this track, or null on a miss
 * @param savedGain gain the saved session sealed with this track's address, or null when the session held none
 * @param gainFoundWhileOpening gain resolved while the descriptor opened, or null when none arrived yet
 */
internal fun startingGain(
    tableGain: Float?,
    savedGain: Float? = null,
    gainFoundWhileOpening: Float? = null,
): Float {
    // What:     `knownStartingGain(...) ?: UNMEASURED_START_GAIN` uses the Elvis operator to fall back to the
    //           unknown-level start gain when no source knew a gain.
    // Why:      The known gain wins; with none, -3 dB is the start level for an unknown song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return knownStartingGain(tableGain, savedGain, gainFoundWhileOpening) ?? UNMEASURED_START_GAIN;
    // ```
    return knownStartingGain(
        tableGain = tableGain,
        savedGain = savedGain,
        gainFoundWhileOpening = gainFoundWhileOpening,
    ) ?: UNMEASURED_START_GAIN
}

// What:     `internal fun startingGainSourceLabel(tableGain, savedGain, gainFoundWhileOpening)` names where a new
//           track's starting gain came from for the start log: `table`, `saved-session`, `cache-while-opening`, or
//           `none`.
// Why:      The emulator check reads one line per start naming the source and the gain, and no track name; a pure
//           rule keeps the four labels identical everywhere and testable without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// function startingGainSourceLabel(
//   tableGain: number | null,
//   savedGain: number | null,
//   gainFoundWhileOpening: number | null,
// ): string {
//   if (tableGain !== null) return "table";
//   if (savedGain !== null) return "saved-session";
//   if (gainFoundWhileOpening !== null) return "cache-while-opening";
//   return "none";
// }
// ```
/**
 * Returns the short label naming where a starting gain came from, for the per-start log line.
 *
 * @param tableGain gain saved in the shared table for this track, or null on a miss
 * @param savedGain gain the saved session sealed with this track's address, or null when the session held none
 * @param gainFoundWhileOpening gain resolved while the descriptor opened, or null when none arrived yet
 */
internal fun startingGainSourceLabel(
    tableGain: Float?,
    savedGain: Float? = null,
    gainFoundWhileOpening: Float? = null,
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
    // What:     `if (savedGain != null) return "saved-session"` picks the saved session's label when the table had
    //           nothing and the sealed selection carried a gain.
    // Why:      A resume by media key and the launch restore start at the saved gain before the cache answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (savedGain !== null) return "saved-session";
    // ```
    if (savedGain != null) {
        return "saved-session"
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
    // What:     Return `"none"` when no source supplied a gain.
    // Why:      The track started at the unknown-level start gain until a late gain arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return "none";
    // ```
    return "none"
}

// What:     `internal fun gainLookupNeeded(tableGain: Float?): Boolean` says whether a load still needs a cache
//           lookup or measurement because the shared table had no gain for the track.
// Why:      A track that had its gain in the table starts at that gain and asks nothing more; a table miss asks the
//           cache while the file opens, also when a saved session carried a possibly stale gain, so a changed file's
//           new measurement arrives as a late gain.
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

// What:     `internal fun lateGainAfterSavedStart(tableGain, savedGain, gainFoundWhileOpening)` returns the cache's
//           answer when it differs from the saved session's gain that started the track, or null otherwise.
// Why:      A saved gain can be out of date after the file was replaced while the app was not running; the start
//           stays at the saved gain and the cache's different answer is applied as a late gain like any other.
//
// In TS you'd write (pseudocode):
// ```ts
// function lateGainAfterSavedStart(tableGain, savedGain, gainFoundWhileOpening): number | null {
//   if (tableGain !== null) return null;
//   if (savedGain === null) return null;
//   if (gainFoundWhileOpening === null) return null;
//   if (gainFoundWhileOpening === savedGain) return null;
//   return gainFoundWhileOpening;
// }
// ```
/**
 * Returns the answer from the cache that differs from the saved session's starting gain, or null when none does.
 *
 * @param tableGain gain saved in the shared table for the track, or null on a miss
 * @param savedGain gain the saved session sealed with this track's address, or null when the session held none
 * @param gainFoundWhileOpening gain resolved while the descriptor opened, or null when none arrived yet
 */
internal fun lateGainAfterSavedStart(
    tableGain: Float?,
    savedGain: Float?,
    gainFoundWhileOpening: Float?,
): Float? {
    // What:     `if (tableGain != null) return null` leaves a table start alone, since a table hit asks nothing
    //           further.
    // Why:      A start whose gain came from the table applies no late answer from this load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (tableGain !== null) return null;
    // ```
    if (tableGain != null) {
        return null
    }
    // What:     `if (savedGain == null) return null` leaves a start that had no saved session gain alone.
    // Why:      A start without a saved gain already uses its opening answer as its starting gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (savedGain === null) return null;
    // ```
    if (savedGain == null) {
        return null
    }
    // What:     `if (gainFoundWhileOpening == null) return null` leaves a start with no cache answer yet alone.
    // Why:      A later answer arrives through the loaded-track gain delivery instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gainFoundWhileOpening === null) return null;
    // ```
    if (gainFoundWhileOpening == null) {
        return null
    }
    // What:     `if (gainFoundWhileOpening == savedGain) return null` drops an answer that agrees with the saved
    //           gain, so the level never moves for an unchanged file.
    // Why:      Only a different answer from the cache is a late gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gainFoundWhileOpening === savedGain) return null;
    // ```
    if (gainFoundWhileOpening == savedGain) {
        return null
    }
    // What:     Return the cache's different answer.
    // Why:      It is applied after the load as a late gain, as the replaced file's new measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return gainFoundWhileOpening;
    // ```
    return gainFoundWhileOpening
}

// What:     `internal data class StartGainResolution` holds one finished load's starting gain, its source label, the
//           gain the track is known to have, and any late gain the cache answered that differs from a saved gain.
// Why:      One pure value keeps the log line, the native load's starting gain, the saved session's known gain, and
//           the late gain in step for a single start.
//
// In TS you'd write (pseudocode):
// ```ts
// type StartGainResolution = {
//   gain: number;
//   source: string;
//   knownGain: number | null;
//   lateGain: number | null;
// };
// ```
/** Starting gain of one load, where it came from, the gain known for the track, and a differing late answer. */
internal data class StartGainResolution(
    /** Gain the native load begins at. */
    val gain: Float,
    /** Short source label for the per-start log line. */
    val source: String,
    /** Gain the track is known to have for the saved session, or null when it started unmeasured. */
    val knownGain: Float?,
    /** Different cache answer to apply after the load, or null when none differs. */
    val lateGain: Float?,
)

// What:     `internal fun resolveStartGain(tableGainAtLoad, readTableGain, savedGain, gainFoundWhileOpening)`
//           resolves a load's start once its file is open, reading the table again only when the load's first read
//           found nothing.
// Why:      The table can fill while a file opens; one more lock-free read just before the native load gives the
//           earlier answer without ever waiting, and a table hit keeps the later lookup away.
//
// In TS you'd write (pseudocode):
// ```ts
// function resolveStartGain(tableGainAtLoad, readTableGain, savedGain, gainFoundWhileOpening) {
//   const tableGain = tableGainAtLoad ?? readTableGain();
//   return {
//     gain: startingGain(tableGain, savedGain, gainFoundWhileOpening),
//     source: startingGainSourceLabel(tableGain, savedGain, gainFoundWhileOpening),
//     knownGain: knownStartingGain(tableGain, savedGain, gainFoundWhileOpening),
//     lateGain: lateGainAfterSavedStart(tableGain, savedGain, gainFoundWhileOpening),
//   };
// }
// ```
/**
 * Resolves the gain one load starts at, reading the shared table through [readTableGain] when its load-time read
 * found nothing.
 *
 * @param tableGainAtLoad gain the table held when the load began, or null on a miss
 * @param readTableGain reads the table once more just before the native load
 * @param savedGain gain the saved session sealed with the track's address, or null when the session held none
 * @param gainFoundWhileOpening gain resolved while the descriptor opened, or null when none arrived yet
 */
internal fun resolveStartGain(
    tableGainAtLoad: Float?,
    readTableGain: () -> Float?,
    savedGain: Float? = null,
    gainFoundWhileOpening: Float? = null,
): StartGainResolution {
    // What:     `val tableGain: Float? = tableGainAtLoad ?: readTableGain()` calls the reader with the Elvis operator
    //           only when the load-time read found no gain.
    // Why:      The file open takes milliseconds in which the table can fill, and a hit at load needs no second read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tableGain = tableGainAtLoad ?? readTableGain();
    // ```
    /** Table gain used for this start, from the load-time read or one fresh read. */
    val tableGain: Float? = tableGainAtLoad ?: readTableGain()
    // What:     `val gain: Float = startingGain(...)` picks the starting gain from the three sources in order.
    // Why:      The native load needs one value before the worker closes the old output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gain = startingGain(tableGain, savedGain, gainFoundWhileOpening);
    // ```
    /** Starting gain the native load begins at. */
    val gain: Float = startingGain(
        tableGain = tableGain,
        savedGain = savedGain,
        gainFoundWhileOpening = gainFoundWhileOpening,
    )
    // What:     `val source: String = startingGainSourceLabel(...)` names the source for the per-start log line.
    // Why:      The emulator check reads which source supplied each start's gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = startingGainSourceLabel(tableGain, savedGain, gainFoundWhileOpening);
    // ```
    /** Short source label for the per-start log line. */
    val source: String = startingGainSourceLabel(
        tableGain = tableGain,
        savedGain = savedGain,
        gainFoundWhileOpening = gainFoundWhileOpening,
    )
    // What:     `val knownGain: Float? = knownStartingGain(...)` keeps the known gain or null for an unmeasured start.
    // Why:      The saved session stores only a known gain, never the unknown-level start of an unmeasured song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const knownGain = knownStartingGain(tableGain, savedGain, gainFoundWhileOpening);
    // ```
    /** Gain the track is known to have, or null when it started unmeasured. */
    val knownGain: Float? = knownStartingGain(
        tableGain = tableGain,
        savedGain = savedGain,
        gainFoundWhileOpening = gainFoundWhileOpening,
    )
    // What:     `val lateGain: Float? = lateGainAfterSavedStart(...)` picks a differing cache answer to apply after
    //           the load.
    // Why:      A saved gain may be stale after the file was replaced while the app did not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lateGain = lateGainAfterSavedStart(tableGain, savedGain, gainFoundWhileOpening);
    // ```
    /** Different cache answer to apply after the load, or null when none differs. */
    val lateGain: Float? = lateGainAfterSavedStart(
        tableGain = tableGain,
        savedGain = savedGain,
        gainFoundWhileOpening = gainFoundWhileOpening,
    )
    // What:     Build one `StartGainResolution` record from the four decided values.
    // Why:      The caller receives them together so the load, log, and saved session cannot disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { gain, source, knownGain, lateGain };
    // ```
    return StartGainResolution(gain = gain, source = source, knownGain = knownGain, lateGain = lateGain)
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
    // Why:      The load's start uses this gain as its starting gain instead of the unknown-level start.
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
//           while a newer file opens; a null lookup leaves the unknown-level start; every other answer is dropped so a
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
    // Why:      The track already started at the unknown-level start gain, so a failed lookup leaves it there.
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
