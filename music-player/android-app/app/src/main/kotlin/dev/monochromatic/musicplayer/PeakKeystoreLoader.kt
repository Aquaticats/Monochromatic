// What:     `package dev.monochromatic.musicplayer` places the quiet keystore loader beside the
//           wrapper and the native bridge that call it.
// Why:      Rust's cache actor calls this loader from its worker threads so Android Keystore
//           is never asked on the main thread or on the cache actor thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Log` writes each keystore outcome, duration and failure class to the app log.
// Why:      The log is the only place a phone run can say why the keystore did not open the cache.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `AtomicReference` holds the worker thread's answer until the bounded wait reads it.
// Why:      one value crosses from the call thread without a lock of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// const result = { value: null as PeakKeystoreAnswer | null };
// ```
import java.util.concurrent.atomic.AtomicReference

/**
 * What:     `KEYSTORE_LOG_TAG` names this file's log lines.
 * Why:      one tag keeps the keystore answer, duration and failure lines together in the log.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const KEYSTORE_LOG_TAG = "PeakKeystore";
 * ```
 */
private const val KEYSTORE_LOG_TAG: String = "PeakKeystore"

// What:     `KEYSTORE_CALL_BOUND_MS` bounds one quiet Android Keystore call.
// Why:      design section 3 bounds every keystore call off the UI thread by the same
//           three seconds its D-Bus steps use, so a hung binder call becomes Unreachable.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_CALL_BOUND_MS = 3_000;
// ```
/** Bound in milliseconds for one quiet keystore call. */
internal const val KEYSTORE_CALL_BOUND_MS: Long = 3_000L

// What:     `KEYSTORE_KIND_OPENED` is the native wire code for an opened secret.
// Why:      JNI carries a primitive int between this loader and the Rust service.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_KIND_OPENED = 0;
// ```
/** Wire code for an opened keystore secret. */
internal const val KEYSTORE_KIND_OPENED: Int = 0

// What:     `KEYSTORE_KIND_NEEDS_YOU` is the native wire code for a keystore waiting on the person.
// Why:      the Rust bridge keeps the four-answer protocol even though Android never produces this answer.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_KIND_NEEDS_YOU = 1;
// ```
/** Wire code for a keystore waiting on the person. */
internal const val KEYSTORE_KIND_NEEDS_YOU: Int = 1

// What:     `KEYSTORE_KIND_UNREACHABLE` is the native wire code for a keystore that did not answer.
// Why:      the Rust actor retries this answer quietly before treating it as Lost.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_KIND_UNREACHABLE = 2;
// ```
/** Wire code for a keystore that did not answer. */
internal const val KEYSTORE_KIND_UNREACHABLE: Int = 2

// What:     `KEYSTORE_KIND_LOST` is the native wire code for a key gone for good.
// Why:      the Rust actor goes on as Lost at once for this answer.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_KIND_LOST = 3;
// ```
/** Wire code for a key gone for good. */
internal const val KEYSTORE_KIND_LOST: Int = 3

// What:     `KEYSTORE_KIND_TIMED_OUT` is the native wire code for a call past its bound that is still running.
// Why:      the Rust actor keeps retrying and joins that same call instead of treating the timeout as a final Lost.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_KIND_TIMED_OUT = 4;
// ```
/** Wire code for a keystore call still running after its bound. */
internal const val KEYSTORE_KIND_TIMED_OUT: Int = 4

/**
 * What:     `class KeystoreCall` keeps one running keystore call and the slot its answer lands in.
 * Why:      a later retry joins that same thread, so a slow cold-start call is not lost when its first bound passes.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class KeystoreCall {
 *   worker: Thread; result: { value: PeakKeystoreAnswer | null }; startedNanos: bigint;
 * }
 * ```
 */
private class KeystoreCall(
    /** Thread that makes the blocking keystore call away from the caller. */
    val worker: Thread,
    /** Slot the call thread fills when the keystore answers. */
    val result: AtomicReference<PeakKeystoreAnswer?>,
    /** Monotone start in nanoseconds, so the log line gives the whole call duration. */
    val startedNanos: Long,
)

// What:     `class PeakKeystoreLoader` performs one bounded quiet keystore call and reports
//           each answer to the notice decision.
// Why:      the native cache service holds this object and calls it from its own worker threads;
//           one loader owns the last opened secret so Rust can read it back with `takeSecret`.
//
// In TS you'd write (pseudocode):
// ```ts
// class PeakKeystoreLoader {
//   private lastSecret: Uint8Array | null = null;
//   loadQuietly(): number { /* bounded call, report, kind */ }
//   takeSecret(): Uint8Array | null { /* return and clear */ }
//   sealSecret(secret: Uint8Array): boolean { /* seal on the platform keystore */ }
// }
// ```
/** Runs one bounded quiet keystore call on a worker thread and reports its answer. */
class PeakKeystoreLoader(
    /** Produces one keystore answer; production asks the AndroidKeyStore wrapper. */
    private val loadAnswer: () -> PeakKeystoreAnswer,
    /** Receives every answer so the shared notice decision sees it the same way as today. */
    private val reportAnswer: (PeakKeystoreAnswer) -> Unit,
    /** Wraps and persists a recovered secret; production writes the sealed file. */
    private val sealAnswer: (ByteArray) -> Boolean = { false },
    /** Bound in milliseconds for one keystore call. */
    private val callTimeoutMs: Long = KEYSTORE_CALL_BOUND_MS,
) {
    /** Secret the last opened answer carried, until `takeSecret` consumes it. */
    private var lastSecret: ByteArray? = null

    /** The one keystore call still running on a worker thread, or null when none is alone. */
    private var inFlight: KeystoreCall? = null

    /**
     * Calls the keystore on a worker thread under [callTimeoutMs], reports the answer,
     * stores any opened secret, and returns the native kind code.
     */
    @Synchronized
    fun loadQuietly(): Int {
        /** Call this attempt waits on, either one already running or a fresh worker. */
        val call: KeystoreCall = inFlight ?: startCall()
        try {
            call.worker.join(callTimeoutMs)
        } catch (_: InterruptedException) {
            Thread.currentThread().interrupt()
            /** Duration the call has spent running when the waiting thread was interrupted. */
            val elapsedMs: Long = (System.nanoTime() - call.startedNanos) / NANOS_PER_MILLI
            Log.i(
                KEYSTORE_LOG_TAG,
                "keystore call answer=Unreachable elapsed_ms=$elapsedMs " +
                    "still_running=${call.worker.isAlive} reason=interrupted",
            )
            reportAnswer(PeakKeystoreAnswer.Unreachable)
            lastSecret = null
            return if (call.worker.isAlive) KEYSTORE_KIND_TIMED_OUT else KEYSTORE_KIND_UNREACHABLE
        }
        if (call.worker.isAlive) {
            /** Duration the still-running call has spent past its bound. */
            val elapsedMs: Long = (System.nanoTime() - call.startedNanos) / NANOS_PER_MILLI
            Log.i(
                KEYSTORE_LOG_TAG,
                "keystore call answer=Unreachable elapsed_ms=$elapsedMs still_running=true bound_ms=$callTimeoutMs",
            )
            reportAnswer(PeakKeystoreAnswer.Unreachable)
            lastSecret = null
            return KEYSTORE_KIND_TIMED_OUT
        }
        /** Answer the worker stored before it exited. */
        val answer: PeakKeystoreAnswer = call.result.get() ?: PeakKeystoreAnswer.Unreachable
        inFlight = null
        /** Whole duration of the call from its start until its answer. */
        val elapsedMs: Long = (System.nanoTime() - call.startedNanos) / NANOS_PER_MILLI
        Log.i(
            KEYSTORE_LOG_TAG,
            "keystore call answer=${answerName(answer)} elapsed_ms=$elapsedMs still_running=false",
        )
        reportAnswer(answer)
        return when (answer) {
            is PeakKeystoreAnswer.Opened -> {
                lastSecret = answer.secret
                KEYSTORE_KIND_OPENED
            }
            PeakKeystoreAnswer.Unreachable -> {
                lastSecret = null
                KEYSTORE_KIND_UNREACHABLE
            }
            PeakKeystoreAnswer.Lost -> {
                lastSecret = null
                KEYSTORE_KIND_LOST
            }
        }
    }

    /** Returns the secret of the last opened answer once, clearing it. */
    fun takeSecret(): ByteArray? {
        /** Secret saved by the last opened answer, or null when none was opened. */
        val secret: ByteArray? = lastSecret
        lastSecret = null
        return secret
    }

    /** Wraps and persists [secret] through the platform keystore and reports whether it was written. */
    fun sealSecret(secret: ByteArray): Boolean {
        /** Monotone start of the seal call so the log line carries its duration. */
        val startedNanos: Long = System.nanoTime()
        /** Whether the platform keystore wrote a new sealed secret file. */
        val sealed: Boolean = try {
            sealAnswer(secret)
        } catch (expectedFailure: Exception) {
            Log.w(
                KEYSTORE_LOG_TAG,
                "keystore seal failed class=${expectedFailure.javaClass.name} " +
                    "code=${numericKeystoreCode(expectedFailure)}",
            )
            false
        }
        /** Whole duration of the seal call. */
        val elapsedMs: Long = (System.nanoTime() - startedNanos) / NANOS_PER_MILLI
        Log.i(KEYSTORE_LOG_TAG, "keystore seal written=$sealed elapsed_ms=$elapsedMs")
        return sealed
    }

    /** Starts one worker thread that makes the blocking keystore call away from the caller. */
    private fun startCall(): KeystoreCall {
        /** Slot the new call thread fills when the keystore answers. */
        val result: AtomicReference<PeakKeystoreAnswer?> = AtomicReference(null)
        /** Monotone start of the new call. */
        val startedNanos: Long = System.nanoTime()
        /** Thread that makes the blocking keystore call away from the caller. */
        val worker: Thread = Thread(
            { result.set(loadAnswer()) },
            "peak-keystore-call",
        )
        worker.isDaemon = true
        worker.start()
        /** Call describing the running worker and its result slot. */
        val call = KeystoreCall(worker, result, startedNanos)
        inFlight = call
        return call
    }

    /** Names one answer kind without exposing any secret. */
    private fun answerName(answer: PeakKeystoreAnswer): String {
        return when (answer) {
            is PeakKeystoreAnswer.Opened -> "Opened"
            PeakKeystoreAnswer.Unreachable -> "Unreachable"
            PeakKeystoreAnswer.Lost -> "Lost"
        }
    }

    /** Companion constants shared by the loader's log lines. */
    private companion object {
        /** Nanoseconds in one millisecond. */
        const val NANOS_PER_MILLI: Long = 1_000_000L
    }
}
