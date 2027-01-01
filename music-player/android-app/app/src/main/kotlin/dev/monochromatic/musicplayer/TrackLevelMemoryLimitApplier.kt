// The one call that applies the "Memory for track levels" setting (D144) to the track-level cache, and the reader
// that passes the device's memory to the Settings control.

// What:     `package dev.monochromatic.musicplayer` places the applier beside the Settings host that calls it.
// Why:      The Settings page and the app warm-up both name this one function.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.app.ActivityManager` reads the device's total memory.
// Why:      D144 bounds the setting's range by the memory the device actually has.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ActivityManager } from "android/app";
// ```
import android.app.ActivityManager

// What:     `import android.content.Context` reaches the activity manager service.
// Why:      Reading the device's memory needs a context, and the reader is called where the context is known.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.util.Log` records what limit the applier was given.
// Why:      The log is the record that the applied limit reached the one entry point.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit` is the value the applier receives.
// Why:      One value names Automatic or a whole-MB size, so the caller passes the setting unchanged.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackLevelMemoryLimit } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit

// What:     `private const val TRACK_LEVEL_MEMORY_LIMIT_LOG_TAG: String = "TrackLevelMemoryLimit"` names the
//           log source.
// Why:      The applied limit is found in logcat under its own tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_LIMIT_LOG_TAG = "TrackLevelMemoryLimit";
// ```
/** Log tag of the memory limit applier. */
private const val TRACK_LEVEL_MEMORY_LIMIT_LOG_TAG: String = "TrackLevelMemoryLimit"

// What:     `private const val BYTES_PER_MEGABYTE: Long = 1_048_576L` is the byte size of one MB of the setting.
// Why:      The device reports memory in bytes while the setting counts whole megabytes of 1,048,576 bytes, the same
//           unit `truepeak-core` `cache_budget.rs` uses.
//
// In TS you'd write (pseudocode):
// ```ts
// const BYTES_PER_MEGABYTE = 1048576n;
// ```
/** Bytes in one megabyte as the setting counts it, matching the native cache budget. */
private const val BYTES_PER_MEGABYTE: Long = 1_048_576L

// What:     `private const val FALLBACK_DEVICE_MEMORY_MB: Int = 2_048` replaces a failed memory read.
// Why:      `truepeak-core` `cache_budget.rs` falls back to a two-gigabyte assumption when the system does not answer,
//           so the control's range and the cache's own default agree on such a device.
//
// In TS you'd write (pseudocode):
// ```ts
// const FALLBACK_DEVICE_MEMORY_MB = 2048;
// ```
/** Device memory in megabytes assumed when the system memory read does not answer. */
private const val FALLBACK_DEVICE_MEMORY_MB: Int = 2_048

// What:     `fun applyTrackLevelMemoryLimit(limit)` is the one function that applies the setting.
// Why:      D144 says the limit is applied once at start and at each change through one function taking automatic or
//           a number of MB; it logs what it was given and hands it to the cache.
//
// In TS you'd write (pseudocode):
// ```ts
// function applyTrackLevelMemoryLimit(
//   limit: TrackLevelMemoryLimit,
//   setLimit: (megabytes: number | null) => void = TruePeakGain.setMemoryLimit,
// ): void {
//   const given = limit.kind === "automatic" ? "automatic" : `${limit.megabytes} MB`;
//   Log.i(TAG, `apply track level memory limit given=${given}`);
//   setLimit(limit.kind === "automatic" ? null : limit.megabytes);
// }
// ```
/**
 * Applies [limit] as the memory limit for track levels, without waiting for the cache.
 *
 * Logs what it was given, as `automatic` or a whole number of megabytes, then hands it to the cache.
 *
 * @param limit Automatic, or the whole number of megabytes the person chose.
 * @param setLimit takes the megabytes, or null for Automatic; the running cache unless a test watches it.
 */
fun applyTrackLevelMemoryLimit(
    limit: TrackLevelMemoryLimit,
    setLimit: (Int?) -> Unit = TruePeakGain::setMemoryLimit,
) {
    // What:     `given` is the spoken form of the limit in the log line: `automatic`, or `N MB`.
    // Why:      D144 asks the function to log what it was given, and the two kinds are named plainly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = limit.kind === "automatic" ? "automatic" : `${limit.megabytes} MB`;
    // ```
    /** `given` is the spoken form of the limit in the log line: `automatic`, or `N MB`. */
    val given: String = when (limit) {
        TrackLevelMemoryLimit.Automatic -> "automatic"
        is TrackLevelMemoryLimit.Chosen -> "${limit.megabytes} MB"
    }
    Log.i(TRACK_LEVEL_MEMORY_LIMIT_LOG_TAG, "apply track level memory limit given=$given")
    // What:     `setLimit(...)` hands the cache null for Automatic, or the chosen number of megabytes.
    // Why:      The cache works Automatic out from the device's memory by itself, so it needs no number for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setLimit(limit.kind === "automatic" ? null : limit.megabytes);
    // ```
    setLimit(
        when (limit) {
            TrackLevelMemoryLimit.Automatic -> null
            is TrackLevelMemoryLimit.Chosen -> limit.megabytes
        },
    )
}

// What:     `fun deviceMemoryMegabytes(context)` returns the device's total memory in whole megabytes.
// Why:      D144 makes the setting's range run up to the device's memory, so the control and its rules need that size.
//
// In TS you'd write (pseudocode):
// ```ts
// function deviceMemoryMegabytes(context: Context): number {
//   const manager = context.getSystemService("activity") as ActivityManager | undefined;
//   if (!manager) return FALLBACK;
//   const info = new MemoryInfo(); manager.getMemoryInfo(info);
//   return Math.min(Number.MAX_SAFE_INTEGER, Math.floor(info.totalMem / BYTES_PER_MEGABYTE));
// }
// ```
/**
 * Returns the device's total memory in whole megabytes, or the two-gigabyte fallback when the system does not answer.
 *
 * @param context any context that reaches the activity manager service.
 */
fun deviceMemoryMegabytes(context: Context): Int {
    // What:     `manager` is the activity manager, or null when the service is unavailable.
    // Why:      The memory read goes through that system service, and a missing service falls back instead of crashing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = context.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager | null;
    // ```
    /** `manager` is the activity manager, or null when the service is unavailable. */
    val manager: ActivityManager? =
        context.applicationContext.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
    if (manager == null) {
        Log.w(TRACK_LEVEL_MEMORY_LIMIT_LOG_TAG, "activity manager unavailable; assuming $FALLBACK_DEVICE_MEMORY_MB MB")
        return FALLBACK_DEVICE_MEMORY_MB
    }
    // What:     `info` is the mutable record that `getMemoryInfo` fills with the device's memory sizes.
    // Why:      `MemoryInfo.totalMem` is the device's total memory in bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = new MemoryInfo();
    // ```
    /** `info` is the mutable record that `getMemoryInfo` fills with the device's memory sizes. */
    val info = ActivityManager.MemoryInfo()
    manager.getMemoryInfo(info)
    // What:     `megabytes` is the total memory in whole megabytes, narrowed into the `Int` range.
    // Why:      The setting counts whole megabytes and its rules take an `Int`; `Long` (not `Int`) holds the raw byte
    //           count before division without overflow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const megabytes = Math.floor(info.totalMem / BYTES_PER_MEGABYTE);
    // ```
    /** `megabytes` is the total memory in whole megabytes, narrowed into the `Int` range. */
    val megabytes: Long = info.totalMem / BYTES_PER_MEGABYTE
    if (megabytes <= 0L) {
        Log.w(
            TRACK_LEVEL_MEMORY_LIMIT_LOG_TAG,
            "memory read returned $megabytes MB; assuming $FALLBACK_DEVICE_MEMORY_MB MB",
        )
        return FALLBACK_DEVICE_MEMORY_MB
    }
    // What:     `return megabytes.coerceAtMost(Int.MAX_VALUE.toLong()).toInt()` narrows the whole-MB memory.
    // Why:      No Android device exceeds the `Int` range of megabytes, and the clamp keeps the conversion total.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(megabytes);
    // ```
    return megabytes.coerceAtMost(Int.MAX_VALUE.toLong()).toInt()
}
