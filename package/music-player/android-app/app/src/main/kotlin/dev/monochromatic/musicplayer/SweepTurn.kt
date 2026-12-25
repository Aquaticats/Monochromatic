// Who measures the library now: the foreground service or the charging job, never both.

// What:     `package` places this beside the service and the run that take turns.
// Why:      both use it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `AtomicInteger` is a whole number that threads change without a lock.
// Why:      the service's wish is read by the charging job's threads before each song.
//
// In TS you'd write (pseudocode):
// ```ts
// let serviceWaiting = 0; // one thread, so a plain number
// ```
import java.util.concurrent.atomic.AtomicInteger

// What:     `Mutex` is a lock that a suspended function waits for without holding a thread.
// Why:      only its holder reads the ledger, measures and writes the ledger.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Mutex } from "async-mutex";
// ```
import kotlinx.coroutines.sync.Mutex

// What:     `withLock` runs a block while holding the lock and gives it back however the block ends.
// Why:      a cancelled sweep must not keep the turn.
//
// In TS you'd write (pseudocode):
// ```ts
// await mutex.runExclusive(block);
// ```
import kotlinx.coroutines.sync.withLock

/**
 * The turn to measure. The foreground service comes first: a charging run that holds the turn takes no further song
 * while the service waits, and one that finds the turn taken does nothing.
 *
 * A lock and not two flags, because both sides write the one ledger file: side by side, the second write would forget
 * what the first recorded.
 */
internal class SweepTurn {
    /** Held by whoever measures. */
    private val measuring = Mutex()

    /** Service sweeps that wait for the turn or hold it. */
    private val serviceSweeps = AtomicInteger(0)

    /** Whether the service waits for the turn or has it. */
    val serviceWants: Boolean
        get() = serviceSweeps.get() > 0

    // What:     `<T>` is a type the caller chooses; `suspend () -> T` is an async function without arguments.
    // Why:      the turn wraps a sweep without caring what it answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function forService<T>(sweep: () => Promise<T>): Promise<T>
    // ```
    /** Runs the service's sweep once the turn is free. */
    suspend fun <T> forService(sweep: suspend () -> T): T {
        serviceSweeps.incrementAndGet()
        try {
            return measuring.withLock { sweep() }
        } finally {
            serviceSweeps.decrementAndGet()
        }
    }

    /** Runs a charging run when nobody else measures; null when the turn is taken. */
    suspend fun <T> forCharging(run: suspend () -> T): T? {
        // What:     `tryLock` takes the lock only when it is free, and says whether it did.
        // Why:      a charging run that waited here would sit on WorkManager's few minutes for nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (mutex.isLocked()) return null;
        // ```
        if (!measuring.tryLock()) {
            return null
        }
        try {
            return if (serviceWants) null else run()
        } finally {
            measuring.unlock()
        }
    }

    /** The one turn of the app's process. */
    companion object {
        /** Shared by the service and the worker. */
        val shared = SweepTurn()
    }
}
