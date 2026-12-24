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
 * How long one opening of a file may take before the app goes past it: the limit playback has always had
 * for opening a track (`RustEngine`'s `OPEN_TIMEOUT_MS`), used for every per-file call of the measuring too.
 */
internal const val FILE_ANSWER_LIMIT_MS: Long = 8_000L

/**
 * How many calls to one provider may stay unanswered before no further one is made to it. Each holds one of the
 * provider process's binder threads, of which Android starts at most fifteen by default (libbinder,
 * `DEFAULT_MAX_BINDER_THREADS`), so this leaves about half of them to playing and listing.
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
        // What: the part of a content address that names the provider.
        // Why:  threads are held per provider process, so the count is per provider.
        val provider: String = providerOf(uri)
        synchronized(unanswered) {
            if (uri in unanswered || unanswered.count { held -> providerOf(held) == provider } >= MAX_UNANSWERED_CALLS) {
                throw FileNotReached("an earlier call about $uri or its provider is still unanswered")
            }
        }
        // What: one flag under one lock that both threads read: who came first, the answer or the limit.
        // Why:  a late answer must be discarded exactly once, and a timely one never.
        val state = CallState()
        val answer: Future<T> = threads.submit<T> {
            try {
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
        }
        return try {
            answer.get(limitMs, TimeUnit.MILLISECONDS)
        } catch (late: TimeoutException) {
            synchronized(unanswered) {
                // The answer may have arrived between the limit and this lock.
                if (state.returned) {
                    return@synchronized
                }
                state.givenUp = true
                unanswered.add(uri)
                Log.w("LimitedProviderCalls", "no answer in $limitMs ms about $uri; going past it")
                throw FileNotReached("$uri did not answer in $limitMs ms", late)
            }
            answeredLate(uri, answer)
        } catch (thrown: ExecutionException) {
            throw FileNotReached("$uri could not be reached", thrown.cause)
        }
    }

    /** Takes the answer that arrived as the limit passed. */
    private fun <T> answeredLate(uri: String, answer: Future<T>): T =
        try {
            answer.get()
        } catch (thrown: ExecutionException) {
            throw FileNotReached("$uri could not be reached", thrown.cause)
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
        var returned: Boolean = false
        var givenUp: Boolean = false
    }
}
