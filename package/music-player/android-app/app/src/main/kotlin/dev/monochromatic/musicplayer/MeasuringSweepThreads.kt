// The threads both measuring jobs read music on (the charging job and the visible analysis service): one place makes
// each of them, all at the lowest priority, and each asks that its reads take turns behind the playing song.

// What:     `package` places these beside the jobs that use them.
// Why:      they share the package's internal names.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Process` is Android's call for a thread's Linux priority.
// Why:      each measuring thread lowers itself to the lowest priority, so the playing song and the screen go first on
//           the processor.
//
// In TS you'd write (pseudocode):
// ```ts
// import { setPriority } from "node:os";
// ```
import android.os.Process

// What:     `Executors` makes pools of threads.
// Why:      each job needs a pool of its own, made in the one place a measuring thread is made.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Worker } from "node:worker_threads";
// ```
import java.util.concurrent.Executors

// What:     `CoroutineDispatcher` decides which thread a suspended function runs on.
// Why:      the jobs are handed one, and tests hand them another.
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

/**
 * Priority of a measuring thread while several may measure: 9, one step above `THREAD_PRIORITY_BACKGROUND` (10).
 *
 * On Android 8 to 12 `androidSetThreadPriority` puts a thread whose priority is 10 or above into the background
 * policy, and a lower one back into the foreground policy (`system/core/libutils/Threads.cpp`). The Pixel 6
 * benchmark in `DECISION.peak-sweep-parallelism.md` measured 4 threads at `THREAD_PRIORITY_DEFAULT` at 130.9
 * songs a minute, 4 at `THREAD_PRIORITY_LOWEST` at 55.5 and 8 at `THREAD_PRIORITY_LOWEST` at 96.7. Nice 9 itself
 * was not measured on the phone yet.
 */
internal const val SEVERAL_MEASURE_PRIORITY: Int = 9

/**
 * Decides whether [worker] takes the next song and sets this thread's priority from the same answer: nice 9 while
 * several may measure, `THREAD_PRIORITY_LOWEST` while one does (D173). Both jobs ask it where they ask how many
 * threads may measure, before each song.
 */
internal fun takeMeasuringSeat(worker: Int, several: Boolean): Boolean {
    Process.setThreadPriority(if (several) SEVERAL_MEASURE_PRIORITY else Process.THREAD_PRIORITY_LOWEST)
    return worker == 0 || several
}

// What:     `class MeasuringSweepThread(...) : Thread` is a kind of thread of its own.
// Why:      code deep in a measuring asks whether it runs on one, to read behind the playing song.
//
// In TS you'd write (pseudocode):
// ```ts
// class MeasuringSweepThread extends Worker {}
// ```
/**
 * A thread of either measuring job, which runs `work`. It starts at `THREAD_PRIORITY_LOWEST`; before each song
 * [takeMeasuringSeat] sets its priority from whether several threads may measure.
 */
internal class MeasuringSweepThread(private val work: Runnable, name: String) : Thread(name) {
    /** Starts at the lowest priority and does the pool's work. */
    override fun run() {
        Process.setThreadPriority(Process.THREAD_PRIORITY_LOWEST)
        work.run()
    }
}

/**
 * The one place a measuring thread is made: [workers] daemon threads named [name], each a [MeasuringSweepThread].
 * Both jobs use it, so every thread that measures takes the same turns behind the playing song.
 */
internal fun measuringSweepDispatcher(workers: Int, name: String): CoroutineDispatcher =
    Executors.newFixedThreadPool(workers) { work ->
        MeasuringSweepThread(work, name).apply { isDaemon = true }
    }.asCoroutineDispatcher()

/** The charging job's pool, made when first used. */
internal val chargingSweepDispatcher: CoroutineDispatcher =
    measuringSweepDispatcher(CHARGING_SWEEP_WORKERS, "peak-sweep-charging")

/**
 * Called on a measuring thread before the native library reads a music file.
 * On a thread of either measuring job it has that thread's reads take turns behind the playing song
 * (`measuring_reads_take_turns.rs`); every other thread reads as before.
 */
internal fun letMeasuringReadsGiveWay() {
    if (Thread.currentThread() is MeasuringSweepThread) {
        PrivateCacheCalls.giveWayOnThisThread()
    }
}
