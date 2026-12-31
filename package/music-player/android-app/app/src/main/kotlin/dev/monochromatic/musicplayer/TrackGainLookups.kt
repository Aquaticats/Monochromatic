// Starts one gain lookup per loaded song on a coroutine scope and hands each answer to the engine.

// What:     `package dev.monochromatic.musicplayer` places this class beside `RustEngine` that uses it.
// Why:      `RustEngine` is in this package and needs no import; the host test drives the launcher with fake
//           callbacks and checks what skipping through many songs leaves running.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import kotlinx.coroutines.CoroutineScope` names the owner of the lookup coroutines.
// Why:      The engine cancels its scope on release, which cancels every pending lookup at once.
//
// In TS you'd write (pseudocode):
// ```ts
// // An AbortController owning the lookup tasks.
// ```
import kotlinx.coroutines.CoroutineScope

// What:     `import kotlinx.coroutines.launch` starts one lookup coroutine and returns at once.
// Why:      A load must not wait for the gain lookup while its descriptor opens.
//
// In TS you'd write (pseudocode):
// ```ts
// void (async () => { ... })();
// ```
import kotlinx.coroutines.launch

/**
 * What:
 *     `internal class TrackGainLookups` launches the engine's gain lookups inside the shared limit.
 * Why:
 *     Skipping through new songs passes one lookup per song through one place, so a later song's
 *     lookup replaces a skipped song's waiting lookup before that lookup opens its file.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class TrackGainLookups {
 *   constructor(scope, measurements, resolve, deliver);
 *   begin(generation: number): void;
 *   launch(generation: number, uri: string): void;
 * }
 * ```
 *
 * @param scope scope that runs the lookup coroutines and owns their cancellation
 * @param measurements shared newest generation and measurement limit for all lookups of one engine
 * @param resolve reads or measures one track's normalization gain; null when the lookup cannot run
 * @param deliver receives each measured gain with the load generation it belongs to
 */
internal class TrackGainLookups(
    /** Scope that runs the lookup coroutines and owns their cancellation. */
    private val scope: CoroutineScope,
    /** Shared newest generation and measurement limit for all lookups of one engine. */
    private val measurements: CurrentTrackMeasurements = CurrentTrackMeasurements(),
    /** Reads or measures one track's normalization gain; null when the lookup cannot run. */
    private val resolve: suspend (String) -> Float?,
    /** Receives each measured gain with the load generation it belongs to. */
    private val deliver: (Int, Float?) -> Unit,
) {
    /**
     * What:
     *     `fun begin(generation: Int)` records `generation` as the newest load.
     * Why:
     *     Older waiting lookups know their song was skipped and leave before opening its file.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * begin(generation: number): void { ... }
     * ```
     *
     * @param generation load generation number of the newest song
     */
    fun begin(generation: Int) {
        measurements.begin(generation)
    }

    /**
     * What:
     *     `fun launch(generation: Int, uri: String)` starts resolving `uri`'s gain for load `generation`
     *     and delivers the answer when it is known.
     * Why:
     *     The lookup runs while the file opens, so the answer can become the starting gain, and a song a
     *     skip left leaves before opening its file.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * launch(generation: number, uri: string): void { ... }
     * ```
     *
     * @param generation load generation the answer belongs to
     * @param uri track whose normalization gain is resolved
     */
    fun launch(generation: Int, uri: String) {
        // What:     `scope.launch { ... }` starts the lookup beside the caller and returns at once.
        // Why:      The lookup runs while the file opens, so the answer can become the starting gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // scope.launch(async () => { ... });
        // ```
        scope.launch {
            measurements.runMeasurement(generation) {
                // What:     `val gain: Float? = resolve(uri)` asks the cache or measures the track.
                // Why:      The answer is the track's level, or null when the lookup cannot run.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const gain = await resolve(uri);
                // ```
                /** Normalization gain from the cache or a measurement, or null when the lookup cannot run. */
                val gain: Float? = resolve(uri)
                // What:     `deliver(generation, gain)` hands the answer to the engine.
                // Why:      The engine applies it to the song of this generation only.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // deliver(generation, gain);
                // ```
                deliver(generation, gain)
            }
        }
    }
}
