// Runs one pass of work per step of a changing value, without a step ever cancelling a pass that is running. The page
// measure refresh uses it so the analysis sweep reporting progress ten times a second no longer throws away the batch
// being read (a cold 10,000 track folder measured 38 batches in the 26 seconds of the sweep, and the rest after it).
// This file is plain coroutine code with no Android types, so JVM tests cover it directly.

// What:     `package ...core` places the helper beside the other platform-independent list and measure logic.
// Why:      The helper has no Android types, so the JVM tests reach it without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch

/** Sentinel for the waiting slot when no step is pending. */
private object NoStep

// What:     `suspend fun <Step> runPassPerStep(steps, combine, pass)` runs [pass] once for the first step and once
//           more after every pass that finished while newer steps had arrived, merging the waiting steps with
//           [combine].
// Why:      A cancel-and-restart per step (what `collectLatest` or an effect keyed on the step does) restarts the pass
//           from the top and discards the batch in flight, so a pass that takes longer than the gap between steps never
//           gets to publish. Here a running pass always finishes, the steps that arrive meanwhile merge into one, and
//           that one starts the next pass, so no step is lost and none starts a second pass at the same time. A step
//           that named songs of another page must not be dropped by an older count-only conflation either, so
//           `combine` lets the caller keep both the songs and the "any page" meaning of a waiting step.
//
// In TS you'd write (pseudocode):
// ```ts
// async function runPassPerStep(steps: AsyncIterable<Step>, combine: (a: Step, b: Step) => Step,
//                               pass: (step: Step) => Promise<void>): Promise<void> {
//   let pending: Step | null = null;
//   for await (const step of steps) {
//     pending = pending === null ? step : combine(pending, step);
//     if (idle) { const next = pending; pending = null; await pass(next); }
//   }
//   if (pending !== null) await pass(pending);
// }
// ```
/**
 * Collects [steps] and runs [pass] for each one, one pass at a time, never cancelling a pass that has started.
 *
 * Steps that arrive while a pass runs are merged with [combine] into one, so a pass runs again at most once after
 * each pass, and only when some step arrived during it. The call returns when [steps] completes and the last pass
 * has finished, and it throws what [pass] throws; cancelling the caller cancels the running pass.
 *
 * @param steps values whose every emission asks for a pass, such as the count of tracks the sweep has finished
 * @param combine merges a waiting step with a newer one, so neither step's meaning is lost while a pass runs
 * @param pass work that one step asks for, which can take much longer than the gap between steps
 */
suspend fun <Step : Any> runPassPerStep(
    steps: Flow<Step>,
    combine: (older: Step, newer: Step) -> Step,
    pass: suspend (step: Step) -> Unit,
) {
    coroutineScope {
        /** Monitor guarding [pending]. */
        val lock: Any = Any()
        /** Latest step not yet passed, merged with every newer one that arrived while a pass ran. */
        var pending: Any = NoStep
        /** Wakes the pass loop when a step arrived or the flow completed. */
        val wake: Channel<Unit> = Channel(Channel.CONFLATED)
        /** Collector feeding [pending] until the steps flow completes. */
        val collector = launch {
            try {
                steps.collect { step ->
                    synchronized(lock) {
                        /** Step already waiting, or [NoStep] when the next pass may start at once. */
                        val waiting: Any = pending
                        /** Step to hold for the next pass. */
                        val chosen: Any = if (waiting === NoStep) step else combine(waiting as Step, step)
                        pending = chosen
                    }
                    wake.trySend(Unit)
                }
            } finally {
                wake.close()
            }
        }
        while (true) {
            /** Step taken for the next pass, or [NoStep] when none is waiting yet. */
            val next: Any = synchronized(lock) {
                /** Step removed from the waiting slot. */
                val taken: Any = pending
                pending = NoStep
                taken
            }
            if (next !== NoStep) {
                pass(next as Step)
            } else {
                /** Whether the collector signalled another step or the end of the flow. */
                val signalled: Boolean = wake.receiveCatching().isSuccess
                if (!signalled) {
                    /** Step that arrived together with the end of the flow. */
                    val last: Any = synchronized(lock) {
                        /** Step removed from the waiting slot. */
                        val taken: Any = pending
                        pending = NoStep
                        taken
                    }
                    if (last === NoStep) {
                        break
                    }
                    pass(last as Step)
                }
            }
        }
        collector.join()
    }
}

// What:     `suspend fun runPassPerStep(steps, pass)` is the count-only form: newer steps replace waiting ones.
// Why:      The analysis progress reports counts, and merging them needs nothing from the older count.
//
// In TS you'd write (pseudocode):
// ```ts
// async function runPassPerStep(steps: AsyncIterable<number>, pass: () => Promise<void>): Promise<void> {
//   await runPassPerStep(steps, (_older, newer) => newer, () => pass());
// }
// ```
/**
 * Collects count-only [steps] and runs [pass] for each one, one pass at a time, never cancelling a pass that has
 * started. Steps that arrive while a pass runs conflate into one newer step.
 *
 * @param steps values whose every emission asks for a pass, such as the count of tracks the sweep has finished
 * @param pass work that one step asks for, which can take much longer than the gap between steps
 */
suspend fun runPassPerStep(steps: Flow<Int>, pass: suspend () -> Unit) {
    runPassPerStep(steps = steps, combine = { _, newer -> newer }) { _ -> pass() }
}
