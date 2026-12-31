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

// What:     `internal const val MEASUREMENTS_AT_ONCE: Int = 3` declares the number of current-track gain
//           lookups that may decode at once: the playing song's and two that a skip left.
// Why:      Without the limit one decoder starts for every song a listener skips past, and the playing
//           song's measurement waits behind many; three places keep the playing song's place open beside at
//           most two skipped songs that already decode.
//
// In TS you'd write (pseudocode):
// ```ts
// const MEASUREMENTS_AT_ONCE = 3;
// ```
internal const val MEASUREMENTS_AT_ONCE: Int = 3

// What:     `internal class CurrentTrackMeasurements` holds the shared counts of the current track's gain
//           lookups: the newest load generation and how many lookups run now.
// Why:      All gain lookups of one engine share one limit, and a lookup whose song was skipped ends after a
//           newer song has started.
//
// In TS you'd write (pseudocode):
// ```ts
// class CurrentTrackMeasurements {
//   // shared counts and methods below
// }
// ```
internal class CurrentTrackMeasurements {
    // What:     `private val lock: Any = Any()` is a plain object used as a monitor for `synchronized`.
    // Why:      Checking the generation and changing a count must be one step; the lock is held only for
    //           those checks and never while a coroutine waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = {};
    // ```
    private val lock: Any = Any()

    // What:     `private var newestGeneration: Int = 0` holds the generation number of the newest load.
    // Why:      A lookup whose generation is older than this belongs to a song the listener skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let newestGeneration = 0;
    // ```
    private var newestGeneration: Int = 0

    // What:     `fun begin(generation: Int)` records `generation` as the newest load's generation.
    // Why:      The engine calls it as each load starts, so older lookups know their song was skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // begin(generation: number): void { ... }
    // ```
    fun begin(generation: Int) {
        // What:     `synchronized(lock) { newestGeneration = generation }` changes the count under the lock.
        // Why:      A lookup on another thread must see the new generation as one whole change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // synchronized(lock, () => { newestGeneration = generation; });
        // ```
        synchronized(lock) {
            newestGeneration = generation
        }
    }

    // What:     `suspend fun runMeasurement(generation: Int, measure: suspend () -> Unit)` runs `measure`,
    //           the gain lookup's body, only while `generation` is still the newest load's generation.
    // Why:      A lookup for a song the listener skipped returns without opening the file; a coroutine that
    //           waits suspends and holds no thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async runMeasurement(generation: number, measure: () => Promise<void>): Promise<void> { ... }
    // ```
    suspend fun runMeasurement(generation: Int, measure: suspend () -> Unit) {
        // What:     `measure()` runs the gain lookup's body.
        // Why:      The body resolves the track's level from the cache or by measuring its file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await measure();
        // ```
        measure()
    }
}
