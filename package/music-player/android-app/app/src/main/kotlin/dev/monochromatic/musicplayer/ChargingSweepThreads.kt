// The threads the charging job measures on: one for every core, all at the lowest priority.

// What:     `package` places these beside the run that uses them.
// Why:      they share the package's internal names.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Process` is Android's call for a thread's Linux priority.
// Why:      each thread lowers itself to the lowest, so the playing song and the screen go first on the processor.
//
// In TS you'd write (pseudocode):
// ```ts
// import { setPriority } from "node:os";
// ```
import android.os.Process

// What:     `Executors` makes pools of threads.
// Why:      the job needs a pool of its own, apart from the foreground service's.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Worker } from "node:worker_threads";
// ```
import java.util.concurrent.Executors

// What:     `CoroutineDispatcher` decides which thread a suspended function runs on.
// Why:      the run is handed one, and tests hand it another.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: there is one event loop and nothing to choose.
// ```
import kotlinx.coroutines.CoroutineDispatcher

// What:     `asCoroutineDispatcher` turns a thread pool into a dispatcher.
// Why:      coroutines can then run on the pool.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in, so there is nothing to import.
// ```
import kotlinx.coroutines.asCoroutineDispatcher

/** Measuring threads of the charging job while several may measure: one for every core. */
internal val CHARGING_SWEEP_WORKERS: Int = Runtime.getRuntime().availableProcessors()

// What:     `class ChargingSweepThread(...) : Thread` is a kind of thread of its own.
// Why:      code deep in a measuring asks whether it runs on one, to read behind the playing song.
//
// In TS you'd write (pseudocode):
// ```ts
// class ChargingSweepThread extends Worker {}
// ```
/** A thread of the charging job, which runs `work` at the lowest priority. */
internal class ChargingSweepThread(private val work: Runnable) : Thread("peak-sweep-charging") {
    /** Lowers the thread's priority and does the pool's work. */
    override fun run() {
        Process.setThreadPriority(Process.THREAD_PRIORITY_LOWEST)
        work.run()
    }
}

/** The charging job's pool, made when first used. */
internal val chargingSweepDispatcher: CoroutineDispatcher =
    Executors.newFixedThreadPool(CHARGING_SWEEP_WORKERS) { work ->
        ChargingSweepThread(work).apply { isDaemon = true }
    }.asCoroutineDispatcher()

/**
 * Called on a measuring thread before the native library reads a music file.
 * On a thread of the charging job it has that thread's reads take turns behind the playing song
 * (`measuring_reads_take_turns.rs`); every other thread reads as before.
 */
internal fun letChargingReadsGiveWay() {
    if (Thread.currentThread() is ChargingSweepThread) {
        PrivateCacheCalls.giveWayOnThisThread()
    }
}
