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

// What:     `AtomicReference` holds the worker thread's answer until the bounded wait reads it.
// Why:      one value crosses from the call thread without a lock of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// const result = { value: null as PeakKeystoreAnswer | null };
// ```
import java.util.concurrent.atomic.AtomicReference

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
// }
// ```
/** Runs one bounded quiet keystore call on a worker thread and reports its answer. */
class PeakKeystoreLoader(
    /** Produces one keystore answer; production asks the AndroidKeyStore wrapper. */
    private val loadAnswer: () -> PeakKeystoreAnswer,
    /** Receives every answer so the shared notice decision sees it the same way as today. */
    private val reportAnswer: (PeakKeystoreAnswer) -> Unit,
    /** Bound in milliseconds for one keystore call. */
    private val callTimeoutMs: Long = KEYSTORE_CALL_BOUND_MS,
) {
    /** Secret the last opened answer carried, until `takeSecret` consumes it. */
    private var lastSecret: ByteArray? = null

    /**
     * Calls the keystore on a worker thread under [callTimeoutMs], reports the answer,
     * stores any opened secret, and returns the native kind code.
     */
    fun loadQuietly(): Int {
        /** Answer the bounded worker call produced, or null when it timed out or failed. */
        val answer: PeakKeystoreAnswer = loadWithBound()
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

    /** Runs one keystore call on its own daemon thread and waits no longer than the bound. */
    private fun loadWithBound(): PeakKeystoreAnswer {
        /** Atomic slot the call thread fills when the keystore answers. */
        val result: AtomicReference<PeakKeystoreAnswer?> = AtomicReference(null)
        /** Thread that makes the blocking keystore call away from the caller. */
        val worker: Thread = Thread(
            { result.set(loadAnswer()) },
            "peak-keystore-call",
        )
        worker.isDaemon = true
        worker.start()
        try {
            worker.join(callTimeoutMs)
        } catch (_: InterruptedException) {
            Thread.currentThread().interrupt()
            return PeakKeystoreAnswer.Unreachable
        }
        if (worker.isAlive) {
            worker.interrupt()
            return PeakKeystoreAnswer.Unreachable
        }
        return result.get() ?: PeakKeystoreAnswer.Unreachable
    }
}
