// What: the package line; every file of the app's main code shares this namespace.
// Why:  the sweep's files call these without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // No keyword: the folder and the module system do this.
// ```
package dev.monochromatic.musicplayer

// What: `Log` is Android's system log.
// Why:  a call that is given up is named in it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: console.warn
// ```
import android.util.Log

// What: the JDK exception a `Future` throws when the call inside it threw; the original is its `cause`.
// Why:  what a provider throws has to reach the caller as "the file was not reached".
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a rejected promise carries the error itself.
// ```
import java.util.concurrent.ExecutionException

// What: the JDK factory for thread pools.
// Why:  a call into another app cannot be interrupted, so it runs on a thread this one can walk away from.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Worker } from 'node:worker_threads';
// ```
import java.util.concurrent.Executors

// What: a handle on work running on another thread, which can be waited for with a limit.
// Why:  the limit is the point of this file.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Promise
// ```
import java.util.concurrent.Future

// What: the unit a JDK wait is given in.
// Why:  the limit is in milliseconds.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: timeouts are milliseconds
// ```
import java.util.concurrent.TimeUnit

// What: the JDK exception a limited wait throws when the time is up.
// Why:  it tells "no answer yet" from an answer.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: AbortSignal.timeout rejects with a TimeoutError.
// ```
import java.util.concurrent.TimeoutException

/**
 * How long one opening of a file may take before the app goes past it: the limit playback has always had for
 * opening a track, used for every per-file call of the measuring too.
 */
internal const val FILE_ANSWER_LIMIT_MS: Long = RustEngine.OPEN_TIMEOUT_MS

/**
 * How many calls to one provider may stay unanswered before no further one is made to it. Each holds one of the
 * provider process's binder threads, of which Android starts at most fifteen unless the process asks otherwise
 * (AOSP `libs/binder/ProcessState.cpp`, `DEFAULT_MAX_BINDER_THREADS`), so this leaves about half of them to
 * playing and listing. The half is a choice; no provider was measured.
 */
internal const val MAX_UNANSWERED_CALLS: Int = 8

/** The app did not get at a file: nothing was learned about the file itself, so nobody calls it broken. */
internal class FileNotReached(message: String, cause: Throwable? = null) : Exception(message, cause)

/** Calls about one file into its provider, none of which is waited for beyond [limitMs]. */
internal object LimitedProviderCalls {
    /** The wait for one answer; a test shortens it. */
    @Volatile
    var limitMs: Long = FILE_ANSWER_LIMIT_MS

    // What: a pool that makes a thread when none is free; daemon threads never keep the process alive.
    // Why:  a thread stuck in a call is lost until the call returns, and the next call needs another one.
    /** Threads the calls run on. */
    private val threads = Executors.newCachedThreadPool { work ->
        Thread(work, "file-answers").apply { isDaemon = true }
    }

    /** Addresses whose call was given up and has not returned yet; guarded by itself. */
    private val unanswered: MutableSet<String> = HashSet()

    /**
     * Returns what [block] answers about the file at [uri], or throws [FileNotReached] when it throws, does not
     * answer in time, or an earlier call about this file or too many calls to its provider are still unanswered.
     * An answer that comes too late goes to [discard], which closes what nobody will use.
     */
    fun <T> call(uri: String, discard: (T) -> Unit = {}, block: () -> T): T {
        refuseWhileUnanswered(uri)
        /** What the two threads know of this call. */
        val state = CallState()
        /** The answer to come. */
        val answer: Future<T> = threads.submit<T> { answerOf(uri, state, discard, block) }
        return try {
            answer.get(limitMs, TimeUnit.MILLISECONDS)
        } catch (late: TimeoutException) {
            if (givesUp(uri, state)) {
                Log.w("LimitedProviderCalls", "no answer in $limitMs ms about $uri; going past it", late)
                throw FileNotReached("$uri did not answer in $limitMs ms", late)
            }
            // The answer arrived as the limit passed; `get` hands it over at once.
            answer.get()
        } catch (thrown: ExecutionException) {
            throw FileNotReached("$uri could not be reached", thrown)
        }
    }

    /** Throws when a call about [uri], or too many to its provider, are still out. */
    private fun refuseWhileUnanswered(uri: String) {
        // Threads are held per provider process, so the count is per provider.
        /** The part of the address that names the provider. */
        val provider: String = providerOf(uri)
        synchronized(unanswered) {
            /** Calls to this provider that are still out. */
            val out: Int = unanswered.count { held -> providerOf(held) == provider }
            if (uri in unanswered || out >= MAX_UNANSWERED_CALLS) {
                throw FileNotReached("an earlier call about $uri or its provider is still unanswered")
            }
        }
    }

    /** Runs [block] on a pool thread and settles what becomes of an answer nobody waits for. */
    private fun <T> answerOf(uri: String, state: CallState, discard: (T) -> Unit, block: () -> T): T =
        try {
            /** What the provider answered. */
            val result: T = block()
            synchronized(unanswered) {
                state.returned = true
                if (state.givenUp) {
                    discard(result)
                }
            }
            result
        } finally {
            synchronized(unanswered) {
                state.returned = true
                if (state.givenUp) {
                    unanswered.remove(uri)
                }
            }
        }

    /** Notes the call about [uri] as given up, unless its answer arrived meanwhile. */
    private fun givesUp(uri: String, state: CallState): Boolean =
        synchronized(unanswered) {
            if (!state.returned) {
                state.givenUp = true
                unanswered.add(uri)
            }
            state.givenUp
        }

    /** Forgets every unanswered call and restores the limit; for tests. */
    fun resetForTests() {
        synchronized(unanswered) { unanswered.clear() }
        limitMs = FILE_ANSWER_LIMIT_MS
    }

    /** `content://<provider>/...` to `<provider>`. */
    private fun providerOf(uri: String): String = uri.substringAfter("://").substringBefore('/')

    /** What has happened to one call; read and written only under [unanswered]. */
    private class CallState {
        /** Whether the call into the provider has come back. */
        var returned: Boolean = false

        /** Whether the caller stopped waiting before it did. */
        var givenUp: Boolean = false
    }
}
