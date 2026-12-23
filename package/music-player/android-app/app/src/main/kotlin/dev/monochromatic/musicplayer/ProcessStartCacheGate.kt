// Holds the process-start warm-up's cache start until a foreground component asks for it or a background sweep run
// finds it has nothing to do, so a worker-only process whose library is unchanged never opens the peak cache while an
// app launch still starts it at once.

// What:     `package dev.monochromatic.musicplayer` places the gate beside the application, activity and services
//           that decide it.
// Why:      all of them run in the one app process and share the warm-up thread's decision.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.util.concurrent.CountDownLatch` is a one-shot wait that a deciding thread releases.
// Why:      the warm-up thread waits until some component says whether the cache is needed, without busy polling.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch } from "java/util/concurrent";
// ```
import java.util.concurrent.CountDownLatch

// What:     `internal object ProcessStartCacheGate` owns the process-start decision.
// Why:      the application's warm-up thread, the launch activity, the services and the sweep worker all pass through
//           this one gate instead of guessing from the process alone why Android started it.
//
// In TS you'd write (pseudocode):
// ```ts
// export const ProcessStartCacheGate = { needCache, cacheNotNeeded, awaitDecision, resetForTests };
// ```
/** Decides once per process whether the warm-up starts the peak cache. */
internal object ProcessStartCacheGate {
    /** Guards [needed] and [decided] so a decision is published once and never overwritten by a later opposite one. */
    private val lock: Any = Any()

    /** Whether the cache was asked for; meaningful only after [decided]. */
    private var needed: Boolean = false

    /** Whether any component has decided for this process. */
    private var decided: Boolean = false

    /** Releases [awaitDecision] once the first decision arrived. */
    private var latch: CountDownLatch = CountDownLatch(1)

    /** Records that this process needs the peak cache, as a foreground launch, service or sweep work does. */
    fun needCache() {
        synchronized(lock) {
            needed = true
            if (!decided) {
                decided = true
                latch.countDown()
            }
        }
    }

    /** Records that a background run has nothing to do, only while no component asked for the cache yet. */
    fun cacheNotNeeded() {
        synchronized(lock) {
            if (decided) {
                return
            }
            needed = false
            decided = true
            latch.countDown()
        }
    }

    /** Blocks the warm-up worker thread until the first decision, and answers whether to start the cache. */
    fun awaitDecision(): Boolean {
        latch.await()
        synchronized(lock) {
            return needed
        }
    }

    /** Forgets the decision; host tests call this between cases. */
    fun resetForTests() {
        synchronized(lock) {
            needed = false
            decided = false
            latch = CountDownLatch(1)
        }
    }
}
