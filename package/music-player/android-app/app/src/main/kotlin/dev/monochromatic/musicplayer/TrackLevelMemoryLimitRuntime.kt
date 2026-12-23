// Holds the memory limit for track levels while the process runs: it applies the saved choice once at start and
// applies each new choice once, never an unchanged value, and saves every change to the session preferences (D144).

// What:     `package dev.monochromatic.musicplayer` places the runtime beside the applier and the preference store.
// Why:      The app warm-up and the Settings host share one process-wide runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` reaches the preference store and the native cache service.
// Why:      The runtime reads and saves through the session preferences and passes the app context to the applier.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit` is the value the runtime holds.
// Why:      Each choice is Automatic or a whole number of megabytes, and equality on it ignores an unchanged pick.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackLevelMemoryLimit } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit

// What:     `internal class TrackLevelMemoryLimitRuntime` owns the applied limit and applies each change once.
// Why:      D144 applies the limit at start and at each change and nowhere else, so one object counts those moments.
//
// In TS you'd write (pseudocode):
// ```ts
// class Runtime {
//   limit;
//   constructor(initial, apply, save) { this.limit = initial; apply(initial); }
//   choose(next) { if (next === this.limit) return; this.limit = next; save(next); apply(next); }
// }
// ```
/**
 * Applies the saved memory limit once on construction and every changed choice once, saving each change.
 *
 * @param initial the saved choice read when the process starts.
 * @param applyLimit the one function that applies a limit; defaults to the app's single applier.
 * @param saveLimit stores a changed choice; defaults to doing nothing so a host test needs no preference file.
 */
internal class TrackLevelMemoryLimitRuntime(
    initial: TrackLevelMemoryLimit,
    private val applyLimit: (TrackLevelMemoryLimit) -> Unit = ::applyTrackLevelMemoryLimit,
    private val saveLimit: (TrackLevelMemoryLimit) -> Unit = { },
) {
    // What:     `var limit: TrackLevelMemoryLimit = initial` is the choice currently in force.
    // Why:      The Settings control reads it and an equal choice is ignored so no second apply happens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // limit: TrackLevelMemoryLimit;
    // ```
    /** The memory limit currently held and applied. */
    var limit: TrackLevelMemoryLimit = initial
        private set

    init {
        // What:     `applyLimit(limit)` applies the saved choice once when the runtime starts.
        // Why:      D144 applies the stored limit once at start, before a track can ask the cache for its gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // applyLimit(limit);
        // ```
        applyLimit(limit)
    }

    // What:     `fun choose(next: TrackLevelMemoryLimit)` applies and saves a changed choice.
    // Why:      A tap, a typed number or a reset changes the limit at once, and choosing the same value does nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // choose(next: TrackLevelMemoryLimit): void {
    //   if (next === this.limit) return;
    //   this.limit = next;
    //   save(next);
    //   apply(next);
    // }
    // ```
    /**
     * Sets [next] as the limit, saving it and applying it once when it differs from the current choice.
     *
     * @param next the choice the control produced; an equal choice is ignored.
     */
    fun choose(next: TrackLevelMemoryLimit) {
        if (next == limit) {
            return
        }
        // What:     `limit = next` records the new choice before the save and apply run.
        // Why:      A repeated equal choice then finds the runtime already at it and applies nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.limit = next;
        // ```
        limit = next
        // What:     `saveLimit(next)` persists the new choice in the session preferences.
        // Why:      D144 makes each change survive a restart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // save(next);
        // ```
        saveLimit(next)
        // What:     `applyLimit(next)` hands the new choice to the one applier function.
        // Why:      D144 applies the limit at each change, and the applier logs what it was given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // apply(next);
        // ```
        applyLimit(next)
    }
}

// What:     `internal object TrackLevelMemoryLimitProcess` owns the one runtime of the process.
// Why:      The app warm-up and the Settings host both start the runtime, and the limit must be applied only once at
//           start even when both ask and when the activity is recreated.
//
// In TS you'd write (pseudocode):
// ```ts
// const processState = { runtime: null };
// const ensureStarted = (context, deviceMemoryMb) => {
//   if (processState.runtime) return processState.runtime;
//   processState.runtime = new Runtime(load(context, deviceMemoryMb));
//   return processState.runtime;
// };
// ```
/** Process-wide owner of the one memory limit runtime, so the saved limit is applied once per process start. */
internal object TrackLevelMemoryLimitProcess {
    // What:     `private var startedRuntime: TrackLevelMemoryLimitRuntime?` is the one runtime once it started.
    // Why:      A second caller shares the first runtime and therefore does not apply the limit a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let startedRuntime: Runtime | null = null;
    // ```
    /** The process's runtime once the first caller started it, or null before process start applied the limit. */
    @Volatile
    private var startedRuntime: TrackLevelMemoryLimitRuntime? = null

    // What:     `fun ensureStarted(context, deviceMemoryMb, applyLimit, saveLimit)` returns the process's runtime.
    // Why:      App warm-up and the Settings host call it; the first call reads the saved setting and applies it once,
    //           and every later call returns the same runtime without applying again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function ensureStarted(context, deviceMemoryMb, apply, save): Runtime {
    //   if (startedRuntime) return startedRuntime;
    //   startedRuntime = new Runtime(context, load(context, deviceMemoryMb), apply, save);
    //   return startedRuntime;
    // }
    // ```
    /**
     * Returns the process's runtime, creating it and applying the saved choice on the first call.
     *
     * @param context app context used to read and save the choice and passed to the applier.
     * @param deviceMemoryMb the device's total memory in whole megabytes, used to clamp the saved choice.
     * @param applyLimit the one function that applies a limit; defaults to the app's single applier.
     * @param saveLimit stores a changed choice; defaults to the session preference store.
     */
    fun ensureStarted(
        context: Context,
        deviceMemoryMb: Int,
        applyLimit: (TrackLevelMemoryLimit) -> Unit = ::applyTrackLevelMemoryLimit,
        saveLimit: (TrackLevelMemoryLimit) -> Unit = { limit ->
            SessionStore.saveTrackLevelMemoryLimit(context = context.applicationContext, limit = limit)
        },
    ): TrackLevelMemoryLimitRuntime {
        // What:     `existing` is the runtime another caller already created, or null before first start.
        // Why:      The lock-free read answers the common second call without taking the lock (NLK).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existing = startedRuntime;
        // if (existing) return existing;
        // ```
        /** `existing` is the runtime another caller already created, or null before first start. */
        val existing: TrackLevelMemoryLimitRuntime? = startedRuntime
        if (existing != null) {
            return existing
        }
        // What:     `synchronized(this)` is the Kotlin lock around the one-time creation.
        // Why:      Warm-up and composition may call at once, and the smallest lock covers only creating the runtime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lock(() => { ... });
        // ```
        synchronized(this) {
            // What:     `created` is the runtime a previous holder of the lock may have made.
            // Why:      Double-checking inside the lock keeps two simultaneous first callers from making two runtimes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const created = startedRuntime;
            // if (created) return created;
            // ```
            /** `created` is the runtime a previous holder of the lock may have made. */
            val created: TrackLevelMemoryLimitRuntime? = startedRuntime
            if (created != null) {
                return created
            }
            // What:     `initial` is the saved choice read from the session preferences for this device.
            // Why:      A missing or unreadable value reads as Automatic, and a chosen size is clamped to the device.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const initial = load(context, deviceMemoryMb);
            // ```
            /** `initial` is the saved choice read from the session preferences for this device. */
            val initial: TrackLevelMemoryLimit = SessionStore.loadTrackLevelMemoryLimit(
                context = context.applicationContext,
                deviceMemoryMb = deviceMemoryMb,
            )
            // What:     `runtime` is the new runtime, whose constructor applies [initial] once.
            // Why:      The process start applies the saved limit exactly here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const runtime = new Runtime(context, initial, apply, save);
            // ```
            /** `runtime` is the new runtime, whose constructor applies [initial] once. */
            val runtime: TrackLevelMemoryLimitRuntime = TrackLevelMemoryLimitRuntime(
                initial = initial,
                applyLimit = applyLimit,
                saveLimit = saveLimit,
            )
            // What:     `startedRuntime = runtime` publishes the runtime for every later caller.
            // Why:      Later calls then return it without applying the limit again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // startedRuntime = runtime;
            // ```
            startedRuntime = runtime
            // What:     `return runtime` hands the runtime to the caller that created it.
            // Why:      The host reads its current limit from the same object every other caller sees.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return runtime;
            // ```
            return runtime
        }
    }

    // What:     `fun resetForTests()` clears the process runtime so a host test starts from a fresh process.
    // Why:      One process holds one runtime in production, while each test case needs its own start apply count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function resetForTests(): void { startedRuntime = null; }
    // ```
    /** Clears the process runtime, letting the next case observe a fresh start. */
    internal fun resetForTests() {
        synchronized(this) {
            startedRuntime = null
        }
    }
}
