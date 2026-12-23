// Holds the process-start warm-up's cache start until something in this process needs the peak cache. A process that
// Android starts only for the background check never opens it while the library is unchanged, and an app launch, also a
// later one in that same process, starts it at once.

// What:     `package dev.monochromatic.musicplayer` places the gate beside the application, activity and services
//           that decide it.
// Why:      all of them run in the one app process and wake the one waiting warm-up thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.util.concurrent.CountDownLatch` is a one-shot wait that a deciding thread releases.
// Why:      the warm-up thread waits until some component needs the cache, without busy polling.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch } from "java/util/concurrent";
// ```
import java.util.concurrent.CountDownLatch

// What:     `internal object ProcessStartCacheGate` lets one thread wait until the cache is needed.
// Why:      the application's warm-up thread cannot see why Android started the process, while the launch activity, the
//           services and a sweep with work each know that they need the cache. Nobody has to say that it is not needed:
//           the waiting thread costs nothing and ends with the process.
//
// In TS you'd write (pseudocode):
// ```ts
// const { promise: needed, resolve: needCache } = Promise.withResolvers<void>();
// ```
/** Lets the warm-up start the peak cache as soon as anything in this process needs it, and not before. */
internal object ProcessStartCacheGate {
    /** Released by the first need; every later need finds it released. */
    @Volatile
    private var needed: CountDownLatch = CountDownLatch(1)

    /** Records that this process needs the peak cache, as a launch, a service or a sweep with work does. */
    fun needCache() {
        needed.countDown()
    }

    /** Blocks the warm-up thread until something needs the cache. */
    fun awaitNeed() {
        needed.await()
    }

    /** Forgets the need; host tests call this between cases. */
    fun resetForTests() {
        needed = CountDownLatch(1)
    }
}
