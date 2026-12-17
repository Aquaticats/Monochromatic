// Condition waits shared by the core unit tests: a suspend wait for coroutine cases and a blocking wait for cases
// that drive real threads, both bounded by one wall-clock limit so a broken test fails instead of hanging.

// What:     `package dev.monochromatic.musicplayer.core` places these waits beside the core tests that call them.
// Why:      Every core test waits the same way, without a private copy of the polling loop in each file.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module namespace comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import java.util.concurrent.TimeUnit
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.withTimeout

/** Longest wall-clock wait for a condition in the core unit tests, in milliseconds. */
internal const val CONDITION_WAIT_LIMIT_MS: Long = 5_000L

/** Milliseconds between two condition checks while a wait polls. */
private const val CONDITION_POLL_MS: Long = 5L

/**
 * Waits until [condition] holds, polling in short delays and failing the case when the limit passes first.
 *
 * @param what names the awaited condition in the timeout message
 * @param condition checked repeatedly; its truth ends the wait
 * @throws AssertionError when [CONDITION_WAIT_LIMIT_MS] passes first
 */
internal suspend fun waitUntil(what: String, condition: () -> Boolean) {
    try {
        withTimeout(CONDITION_WAIT_LIMIT_MS) {
            while (!condition()) {
                delay(CONDITION_POLL_MS)
            }
        }
    } catch (timeout: TimeoutCancellationException) {
        throw AssertionError("Timed out waiting for $what.", timeout)
    }
}

/**
 * Waits on a real thread until [condition] holds, failing the case when [limitMs] passes first.
 *
 * @param what names the awaited condition in the timeout message
 * @param limitMs longest wall-clock wait in milliseconds
 * @param condition checked repeatedly; its truth ends the wait
 * @throws AssertionError when [limitMs] passes first
 */
internal fun waitUntilBlocking(what: String, limitMs: Long, condition: () -> Boolean) {
    /** Wall-clock instant at which the wait gives up, in monotonic nanoseconds. */
    val deadline: Long = System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(limitMs)
    while (!condition()) {
        if (System.nanoTime() >= deadline) {
            throw AssertionError("Timed out waiting for $what.")
        }
        Thread.sleep(CONDITION_POLL_MS)
    }
}
