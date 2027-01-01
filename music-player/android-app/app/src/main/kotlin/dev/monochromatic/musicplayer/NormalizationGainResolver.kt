// Resolves one track's normalization gain off the main thread: fingerprints the track, opens its descriptor through
// the time-limited opener, and hands the open descriptor to the native gain call.

// What:     `package dev.monochromatic.musicplayer` places this resolver beside the engine that uses it.
// Why:      It takes only plain callbacks and a Closeable descriptor, so a JVM unit test drives it without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.io.Closeable` names the close contract of the descriptor the resolver hands to the native
//           call and closes after.
// Why:      Both `ParcelFileDescriptor` and the test's fake descriptor implement it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Closeable } from "java/io";
// ```
import java.io.Closeable

// What:     `import kotlinx.coroutines.CoroutineDispatcher` decides which pool runs the blocking descriptor open.
// Why:      The open asks the media provider, so it must run off the caller's Default compute thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CoroutineDispatcher } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.CoroutineDispatcher

// What:     `import kotlinx.coroutines.suspendCancellableCoroutine` bridges the callback-based timed open to a
//           suspend function.
// Why:      The gain resolution already runs in a coroutine and needs the open's result as a value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { suspendCancellableCoroutine } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.suspendCancellableCoroutine

// What:     `import kotlin.coroutines.resume` completes that suspension with the open's outcome.
// Why:      The timed opener reports its outcome through a callback.
//
// In TS you'd write (pseudocode):
// ```ts
// // No direct syntax; resumes the awaited promise.
// ```
import kotlin.coroutines.resume

// What:     `internal class NormalizationGainResolver<T : Closeable>(...)` owns the open, its time limit, and the
//           native gain call for one track's normalization.
// Why:      Putting the whole resolution here keeps the blocking provider open behind `TimedDescriptorOpen`, so a
//           stalled provider costs one timeout and a closed late descriptor instead of a pinned Default thread.
//
// In TS you'd write (pseudocode):
// ```ts
// class NormalizationGainResolver<T extends Closeable> {
//   constructor(opts: { dispatcher; timeoutMs; fingerprintOf; openDescriptor; resolveGain; report });
//   async resolve(uri: string): Promise<number | null>;
// }
// ```
/**
 * Resolves one track's normalization gain through a time-limited descriptor open.
 *
 * @param dispatcher pool that runs the blocking file-descriptor open, never the caller's compute thread
 * @param timeoutMs how long the provider may take before the open is abandoned
 * @param fingerprintOf returns the track's cache key, or null when the file has no stable key
 * @param openDescriptor the blocking provider open, returning null when the file cannot be opened
 * @param resolveGain native gain call given the open descriptor and the cache key
 * @param report receives an exception the opener threw
 */
internal class NormalizationGainResolver<T : Closeable>(
    dispatcher: CoroutineDispatcher,
    timeoutMs: Long,
    private val fingerprintOf: suspend (String) -> Long?,
    openDescriptor: (String) -> T?,
    private val resolveGain: (T, Long) -> Float,
    report: (String, Exception) -> Unit,
) {
    /** Opens and times the descriptor on the IO pool, closing a descriptor that arrives after the time limit. */
    private val timedOpen: TimedDescriptorOpen<T> =
        TimedDescriptorOpen(dispatcher, timeoutMs, openDescriptor, report)

    /** Stops accepting opens, cancels the watchdog, and closes any descriptor that arrives late. */
    fun close() {
        timedOpen.close()
    }

    /**
     * Resolves the track's normalization gain, or returns null when it cannot be fingerprinted or opened in time.
     *
     * @param uri track location to resolve
     */
    suspend fun resolve(uri: String): Float? {
        /** Cache key of the track, or null when the provider reports no stable size. */
        val fingerprint: Long = fingerprintOf(uri) ?: return null
        /** Result of the time-limited descriptor open. */
        val outcome: DescriptorOutcome<T> = suspendCancellableCoroutine { continuation ->
            timedOpen.open(uri) { result ->
                if (continuation.isActive) {
                    continuation.resume(result)
                } else if (result is DescriptorOutcome.Opened) {
                    result.descriptor.close()
                }
            }
        }
        /** Open descriptor, or null when the provider refused or timed out. */
        val descriptor: T = when (outcome) {
            is DescriptorOutcome.Opened -> outcome.descriptor
            DescriptorOutcome.Unavailable, DescriptorOutcome.TimedOut -> return null
        }
        return descriptor.use { open -> resolveGain(open, fingerprint) }
    }
}
