// What current-track gain lookups share: which song is newest and the limit on how many may measure at once.
// Plain Kotlin with coroutines and no Android types, so the host JVM checks every case without a device.

// What:     `package dev.monochromatic.musicplayer` places this class beside `RustEngine` that uses it.
// Why:      `RustEngine` is in this package and needs no import; the host test in the same package reaches it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import kotlinx.coroutines.CompletableDeferred` brings in a one-shot promise a coroutine awaits
//           and another completes.
// Why:      A lookup waiting for a measurement place or for a newer song suspends on one and holds no thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // A promise with an externally callable resolve().
// ```
import kotlinx.coroutines.CompletableDeferred

/**
 * What:
 *     `internal const val MEASUREMENTS_AT_ONCE: Int = 3` declares the number of current-track gain
 *     lookups that may decode at once: the playing song's and two that a skip left.
 * Why:
 *     Without the limit one decoder starts for every song a listener skips past, and the playing
 *     song's measurement waits behind many; three places keep the playing song's place open beside at
 *     most two skipped songs that already decode.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const MEASUREMENTS_AT_ONCE = 3;
 * ```
 */
internal const val MEASUREMENTS_AT_ONCE: Int = 3

/**
 * What:
 *     `private sealed interface Admission` is the closed set of answers one check of the shared counts
 *     can give: a measurement place was taken, the song was skipped, or the lookup must wait.
 * Why:
 *     A `when` over the three cases keeps the place taken, left and waiting paths explicit.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type Admission = { kind: "taken" } | { kind: "skipped" } | { kind: "wait"; signal: Promise<void> };
 * ```
 */
private sealed interface Admission {
    /**
     * What:
     *     `data object Taken : Admission` is the answer that one measurement place is now this lookup's
     *     until it lets go.
     * Why:
     *     The caller runs the measurement body only after this answer.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const taken = { kind: "taken" };
     * ```
     */
    data object Taken : Admission

    /**
     * What:
     *     `data object Skipped : Admission` is the answer that the song was skipped before a place was free.
     * Why:
     *     The lookup leaves without opening its file.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const skipped = { kind: "skipped" };
     * ```
     */
    data object Skipped : Admission

    /**
     * What:
     *     `data class Wait(val signal: CompletableDeferred<Unit>)` carries the signal to await when no
     *     place is free now.
     * Why:
     *     Awaiting it suspends the lookup without holding a thread until a place frees or a song starts.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * type Wait = { kind: "wait"; signal: Promise<void> };
     * ```
     *
     * @param signal signal completed by the next freed place or newer song start
     */
    data class Wait(
        /** Signal completed by the next freed place or newer song start. */
        val signal: CompletableDeferred<Unit>,
    ) : Admission
}

/**
 * What:
 *     `internal class CurrentTrackMeasurements` holds the shared counts of the current track's gain
 *     lookups: the newest load generation and how many lookups run now.
 * Why:
 *     All gain lookups of one engine share one limit, and a lookup whose song was skipped ends after a
 *     newer song has started.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class CurrentTrackMeasurements {
 *   // shared counts and methods below
 * }
 * ```
 */
internal class CurrentTrackMeasurements {
    /**
     * What:
     *     `private val lock: Any = Any()` is a plain object used as a monitor for `synchronized`.
     * Why:
     *     Checking the generation and changing a count must be one step; the lock is held only for
     *     those checks and never across a suspension, so a waiting coroutine holds no thread.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const lock = {};
     * ```
     */
    private val lock: Any = Any()

    /**
     * What:
     *     `private var newestGeneration: Int = 0` holds the generation number of the newest load.
     * Why:
     *     A lookup whose generation is older than this belongs to a song the listener skipped.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let newestGeneration = 0;
     * ```
     */
    private var newestGeneration: Int = 0

    /**
     * What:
     *     `private var running: Int = 0` counts the gain lookups inside their measurement body now.
     * Why:
     *     A lookup takes a place only while this count is below `MEASUREMENTS_AT_ONCE`.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let running = 0;
     * ```
     */
    private var running: Int = 0

    /**
     * What:
     *     `private var wake: CompletableDeferred<Unit> = CompletableDeferred()` is the signal waiting
     *     lookups await until a place frees or a newer song starts.
     * Why:
     *     Completing it wakes every waiter at once without holding a thread, and a fresh one replaces it
     *     for the next wait.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let wake = makeDeferred<void>();
     * ```
     */
    private var wake: CompletableDeferred<Unit> = CompletableDeferred()

    /**
     * What:
     *     `fun begin(generation: Int)` records `generation` as the newest load's generation and wakes
     *     waiting lookups.
     * Why:
     *     The engine calls it as each load starts, so older waiting lookups wake, see their song was
     *     skipped, and leave before opening the file.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * begin(generation: number): void { ... }
     * ```
     *
     * @param generation load generation number of the newest song
     */
    fun begin(generation: Int) {
        // What:     `val woken: CompletableDeferred<Unit>? = synchronized(lock) { ... }` changes the newest
        //           generation under the lock and takes the old wake signal, or null when the generation held.
        // Why:      A lookup on another thread must see the new generation as one whole change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const woken = synchronized(lock, () => {
        //   if (newestGeneration === generation) return null;
        //   newestGeneration = generation;
        //   const old = wake; wake = makeDeferred<void>(); return old;
        // });
        // ```
        /** Signal of the lookups waiting before this song started, or null when the generation did not change. */
        val woken: CompletableDeferred<Unit>? = synchronized(lock) {
            if (newestGeneration == generation) {
                return@synchronized null
            }
            newestGeneration = generation
            /** Signal the waiting lookups hold now. */
            val old: CompletableDeferred<Unit> = wake
            wake = CompletableDeferred()
            return@synchronized old
        }
        // What:     `if (woken != null) { woken.complete(Unit) }` wakes every waiting lookup.
        // Why:      Each wakes, sees whether its song was skipped, and leaves or checks for a place again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (woken != null) woken.resolve();
        // ```
        if (woken != null) {
            woken.complete(Unit)
        }
    }

    /**
     * What:
     *     `suspend fun runMeasurement(generation: Int, measure: suspend () -> Unit)` runs `measure`,
     *     the gain lookup's body, only while `generation` is still the newest load's generation and a
     *     measurement place is free.
     * Why:
     *     A lookup for a song the listener skipped returns without opening the file, and no more than
     *     three measurements decode at once while a waiting coroutine holds no thread.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * async runMeasurement(generation: number, measure: () => Promise<void>): Promise<void> { ... }
     * ```
     *
     * @param generation load generation number this lookup belongs to
     * @param measure gain lookup body to run while the place is held
     */
    suspend fun runMeasurement(generation: Int, measure: suspend () -> Unit) {
        // What:     `while (true) { ... }` checks the generation and the count again after each wake, since
        //           another lookup may have taken the place first.
        // Why:      Taking a place under the lock means two lookups can never both take the last one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        while (true) {
            // What:     `val admission: Admission = synchronized(lock) { ... }` decides one step under the lock.
            // Why:      The check of the generation and the change of the count are one indivisible step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const admission = synchronized(lock, () => { ... });
            // ```
            /** What this check of the shared counts allows. */
            val admission: Admission = synchronized(lock) {
                // What:     `if (newestGeneration != generation) return Skipped` ends a lookup whose song a
                //           skip left.
                // Why:      The listener moved on, so this lookup must not open the file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (newestGeneration !== generation) return { kind: "skipped" };
                // ```
                if (newestGeneration != generation) {
                    return@synchronized Admission.Skipped
                }
                // What:     `if (running < MEASUREMENTS_AT_ONCE) { running += 1; return Taken }` takes a free
                //           place.
                // Why:      Generation matched and a place is free, so this lookup measures now.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (running < MEASUREMENTS_AT_ONCE) { running += 1; return { kind: "taken" }; }
                // ```
                if (running < MEASUREMENTS_AT_ONCE) {
                    running += 1
                    return@synchronized Admission.Taken
                }
                // What:     `return Wait(wake)` hands back the signal to await outside the lock.
                // Why:      The place must be freed or a newer song started before this lookup retries.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: "wait", signal: wake };
                // ```
                return@synchronized Admission.Wait(wake)
            }
            when (admission) {
                Admission.Skipped -> {
                    // What:     `return` ends a lookup whose song the listener skipped.
                    // Why:      The listener skipped this song, so it starts no decoder of its own.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return;
                    // ```
                    return
                }
                Admission.Taken -> {
                    try {
                        // What:     `measure()` runs the gain lookup's body while this lookup holds the place.
                        // Why:      The body resolves the track's level from the cache or by measuring its file.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // await measure();
                        // ```
                        measure()
                    } finally {
                        // What:     `running -= 1` frees the place, and the wake after it lets the next lookup
                        //           take it.
                        // Why:      The place frees even when this measurement threw or was cancelled.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // synchronized(lock, () => { running -= 1; }); wakeAll();
                        // ```
                        /** Signal to wake waiting lookups after the place is freed. */
                        val old: CompletableDeferred<Unit> = synchronized(lock) {
                            running -= 1
                            /** Signal the waiting lookups hold now. */
                            val previous: CompletableDeferred<Unit> = wake
                            wake = CompletableDeferred()
                            return@synchronized previous
                        }
                        old.complete(Unit)
                    }
                    return
                }
                is Admission.Wait -> {
                    // What:     `admission.signal.await()` suspends until a place frees or a newer song starts,
                    //           holding no thread, and then checks again.
                    // Why:      A waiting lookup must not block its IO thread while a long decode runs.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // await admission.signal;
                    // ```
                    admission.signal.await()
                }
            }
        }
    }
}
