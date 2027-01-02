package screensonce.runtime

// What: `import androidx.compose.runtime.Composable` marks the composable that flushes queued changes.
// Why: every generated component root calls it after composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.runtime.SideEffect` runs the flush after a composition completes.
// Why: a changed callback runs in a later turn than the handler that assigned the property.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SideEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.SideEffect

// What: `import androidx.compose.runtime.getValue` brings the `by` delegate operator for Compose state reads.
// Why: the queue's pending version is Compose state, so scheduling a change triggers recomposition.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.getValue

// What: `import androidx.compose.runtime.mutableStateOf` creates the queue's Compose state version.
// Why: queuing a changed callback must reach composition even when no property value is read during the handler.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf

// What: `import androidx.compose.runtime.setValue` brings the write delegate for Compose state.
// Why: scheduling increments the pending version through Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.setValue

// What: `object SlintChangeQueue` holds the property change checks queued for a later event-loop turn.
// Why: Slint queues `changed` callbacks, collapses several changes into one run, and stops after ten passes.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintChangeQueue = { version: 0, pending: [] as (() => void)[], schedule(fn) { ... }, flush() { ... } };
// ```
object SlintChangeQueue {
    // What: `var pendingVersion: Int by mutableStateOf(0)` counts every queued change check.
    // Why: the component root reads it so queuing a check schedules composition, whose side effect flushes the queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pendingVersion = state(0);
    // ```
    var pendingVersion: Int by mutableStateOf(0)
        // Only the queue itself bumps the version.
        private set

    // What: `private val pending = ArrayList<() -> Unit>()` holds the checks waiting for the next turn.
    // Why: each property queues one check that reads its latest value when it runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending: (() => void)[] = [];
    // ```
    private val pending = ArrayList<() -> Unit>()

    // What: `fun schedule(change: () -> Unit)` adds one check to the queue and marks a composition needed.
    // Why: assignments inside a handler return at once while the changed callback waits for a later turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function schedule(change) { pending.push(change); pendingVersion += 1; }
    // ```
    fun schedule(change: () -> Unit) {
        // The check waits for the next flush.
        pending.add(change)
        // The version bump brings the component root back to run its side effect.
        pendingVersion += 1
        println("SLINTSCHED pending=${pending.size} version=$pendingVersion")
    }

    // What: `fun flush()` runs queued checks in passes, at most ten, as Slint caps a changed chain.
    // Why: a changed callback may assign another property and queue another callback for the next pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function flush() { let pass = 0; while (pending.length > 0 && pass < 10) { const batch = pending.splice(0); for (const change of batch) change(); pass += 1; } pending.length = 0; }
    // ```
    fun flush() {
        println("SLINTFLUSH start pending=${pending.size}")
        // Count the passes so a self-perpetuating chain terminates.
        var pass = 0
        // Each pass drains the checks that were queued before it began.
        while (pending.isNotEmpty() && pass < 10) {
            // Snapshot the queued checks before running any, because one may enqueue another.
            val batch = pending.toList()
            // Clear the queue for the next pass.
            pending.clear()
            // Run every check in this pass.
            for (change in batch) {
                change()
            }
            // Count the pass.
            pass += 1
        }
        // Slint stops after ten passes and leaves the remaining checks uninvoked.
        pending.clear()
        println("SLINTFLUSH end")
    }
}

// What: `@Composable fun FlushSlintChanges()` subscribes a component root to the change queue and flushes it after composition.
// Why: a queued changed callback runs in the next turn of the event loop, after the current composition completes.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FlushSlintChanges() { const version = SlintChangeQueue.pendingVersion; SideEffect(() => { if (version !== 0) SlintChangeQueue.flush(); }); }
// ```
@Composable
fun FlushSlintChanges() {
    // Reading the version subscribes this composition to newly queued checks.
    val version = SlintChangeQueue.pendingVersion
    // Flush after the composition completes so no property is written while Compose composes.
    SideEffect {
        println("SLINTFLUSHEFFECT version=$version")
        // A zero version has nothing queued yet.
        if (version != 0) {
            SlintChangeQueue.flush()
        }
    }
}
