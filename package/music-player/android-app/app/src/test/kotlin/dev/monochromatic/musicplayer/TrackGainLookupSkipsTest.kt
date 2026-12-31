// Host-JVM cases of skipping through new songs: at most the playing song's measurement and two that a skip
// left run at once. Every track name and generation number here is invented.

// What:     `package dev.monochromatic.musicplayer` places this test beside `TrackGainLookups`.
// Why:      The launcher is internal to this package, and no Android type is needed to drive it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.util.concurrent.ConcurrentHashMap` brings in a set safe to change from many threads.
// Why:      Each lookup records its answer from its own coroutine while the test reads the set.
//
// In TS you'd write (pseudocode):
// ```ts
// // A plain Set suffices in single-threaded JS.
// ```
import java.util.concurrent.ConcurrentHashMap

// What:     `import java.util.concurrent.atomic.AtomicInteger` brings in an integer changed safely from many
//           threads.
// Why:      The cases count active lookups and their peak while coroutines run side by side.
//
// In TS you'd write (pseudocode):
// ```ts
// // A shared counter in a single-threaded runtime.
// ```
import java.util.concurrent.atomic.AtomicInteger

// What:     `import kotlinx.coroutines.CompletableDeferred` brings in a one-shot promise a coroutine awaits
//           and another completes.
// Why:      The cases hold a measurement at its start until the release, as a slow decode does.
//
// In TS you'd write (pseudocode):
// ```ts
// // A promise with an externally callable resolve().
// ```
import kotlinx.coroutines.CompletableDeferred

// What:     `import kotlinx.coroutines.CoroutineScope` names the owner of the lookup coroutines.
// Why:      The launcher starts its lookups in this scope, as the engine's resolve scope does.
//
// In TS you'd write (pseudocode):
// ```ts
// // An AbortController owning the lookup tasks.
// ```
import kotlinx.coroutines.CoroutineScope

// What:     `import kotlinx.coroutines.Dispatchers` provides the dispatcher the test scope uses.
// Why:      `Dispatchers.Unconfined` starts each lookup at once on the calling thread, so the case is not a
//           race between threads.
//
// In TS you'd write (pseudocode):
// ```ts
// // No equivalent; running an async function calls it synchronously until its first await.
// ```
import kotlinx.coroutines.Dispatchers

// What:     `import kotlinx.coroutines.SupervisorJob` builds a job whose children fail independently.
// Why:      The test scope owns the jobs the launcher starts and cancels them at the end.
//
// In TS you'd write (pseudocode):
// ```ts
// // A parent task owning its children.
// ```
import kotlinx.coroutines.SupervisorJob

// What:     `import kotlinx.coroutines.cancel` ends the test scope and its lookups.
// Why:      No coroutine may outlive a case.
//
// In TS you'd write (pseudocode):
// ```ts
// // abortController.abort()
// ```
import kotlinx.coroutines.cancel

// What:     `import kotlinx.coroutines.delay` suspends a coroutine for a short time.
// Why:      The polling loop waits for the playing song's delivery without holding a thread.
//
// In TS you'd write (pseudocode):
// ```ts
// const delay = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
// ```
import kotlinx.coroutines.delay

// What:     `import kotlinx.coroutines.runBlocking` runs a suspend test body on the test thread.
// Why:      A JUnit case cannot itself be a suspend function.
//
// In TS you'd write (pseudocode):
// ```ts
// // Top-level await in a test body.
// ```
import kotlinx.coroutines.runBlocking

// What:     `import kotlinx.coroutines.withTimeout` fails a suspend block when it outlasts a limit.
// Why:      A mutant that never delivers the playing song's answer fails the case instead of hanging Gradle.
//
// In TS you'd write (pseudocode):
// ```ts
// // A bounded race between the work and a timer.
// ```
import kotlinx.coroutines.withTimeout

// What:     `import org.junit.Assert.assertTrue` brings in JUnit's boolean assertion.
// Why:      The cases assert the concurrency limit and that the playing song was measured.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks a method as a JUnit case.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

/** Longest run in milliseconds of one case. */
private const val CASE_LIMIT_MS: Long = 10_000L

/** Interval in milliseconds between checks while a case waits for progress. */
private const val POLL_MS: Long = 5L

/** Count of uncached songs the listener skips through in one case. */
private const val TRACKS: Int = 16

/** Gain an invented measurement answers. */
private const val MEASURED_GAIN: Float = 0.625f

/** Folder part of every invented track address. */
private const val INVENTED_FOLDER: String = "content://invented/A/"

/** Name the invented track of generation [generation] has. */
private fun trackUri(generation: Int): String = INVENTED_FOLDER + generation.toString().padStart(2, '0') + ".flac"

/** Generation encoded in an invented track address. */
private fun generationOf(uri: String): Int = uri.substringAfterLast('/').substringBefore('.').toInt()

// What:     `class TrackGainLookupSkipsTest` holds the cases of skipping through many new songs.
// Why:      A listener pressing Next through a new folder must not leave one decoder running per song passed
//           over, and the song that plays must still be measured beside the skipped ones.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("TrackGainLookups skipping", () => { /* cases */ });
// ```
class TrackGainLookupSkipsTest {
    /** Skipping through uncached songs leaves at most the playing song and two skipped songs measuring. */
    @Test(timeout = CASE_LIMIT_MS)
    fun skippingThroughManyNewSongsLeavesAtMostTwoSkippedMeasurementsRunning() = runBlocking {
        /** Scope that starts each lookup at once on the test thread. */
        val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
        /** Gate that holds every started measurement, as a slow decode does. */
        val releaseMeasurements: CompletableDeferred<Unit> = CompletableDeferred()
        /** Measurements inside their body now. */
        val active: AtomicInteger = AtomicInteger(0)
        /** Largest count of measurements inside their body at once. */
        val peak: AtomicInteger = AtomicInteger(0)
        /** Generations whose lookup opened their track. */
        val opened: MutableSet<Int> = ConcurrentHashMap.newKeySet()
        /** Generations whose measured gain was delivered. */
        val delivered: MutableSet<Int> = ConcurrentHashMap.newKeySet()
        /** Gain lookups under test, wired to the counting measurement and delivery. */
        val lookups: TrackGainLookups = TrackGainLookups(
            scope = scope,
            resolve = { uri: String ->
                /** Load generation this invented track belongs to. */
                val generation: Int = generationOf(uri)
                opened += generation
                /** Measurements inside their body after this one entered. */
                val runningNow: Int = active.incrementAndGet()
                peak.updateAndGet { previous: Int -> maxOf(previous, runningNow) }
                try {
                    releaseMeasurements.await()
                } finally {
                    active.decrementAndGet()
                }
                MEASURED_GAIN
            },
            deliver = { generation: Int, _: Float? -> delivered += generation },
        )
        try {
            for (number in 1..TRACKS) {
                lookups.begin(number)
                lookups.launch(number, trackUri(number))
            }
            /** Largest count of measurements seen while the skipped songs were held. */
            val observedPeak: Int = peak.get()
            assertTrue(
                "skipping through $TRACKS new songs left $observedPeak measurements running; only the playing song and at most two skipped songs may measure at once",
                observedPeak <= MEASUREMENTS_AT_ONCE,
            )
            releaseMeasurements.complete(Unit)
            withTimeout(CASE_LIMIT_MS) {
                while (!delivered.contains(TRACKS)) {
                    delay(POLL_MS)
                }
            }
            assertTrue("the song that plays is measured", opened.contains(TRACKS))
            for (skipped in MEASUREMENTS_AT_ONCE + 1 until TRACKS) {
                assertTrue(
                    "the skipped song of generation $skipped opened no file",
                    !opened.contains(skipped),
                )
            }
        } finally {
            releaseMeasurements.complete(Unit)
            scope.cancel()
        }
    }

    /** The song a skip lands on is measured beside the one it left. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNextSongIsMeasuredWhileTheSkippedOneStillIs() = runBlocking {
        /** Scope that starts each lookup at once on the test thread. */
        val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
        /** Gate that holds every started measurement, as a slow decode does. */
        val releaseMeasurements: CompletableDeferred<Unit> = CompletableDeferred()
        /** Generations whose lookup opened their track. */
        val opened: MutableSet<Int> = ConcurrentHashMap.newKeySet()
        /** Gain lookups under test, wired to the counting measurement and delivery. */
        val lookups: TrackGainLookups = TrackGainLookups(
            scope = scope,
            resolve = { uri: String ->
                val generation: Int = generationOf(uri)
                opened += generation
                releaseMeasurements.await()
                MEASURED_GAIN
            },
            deliver = { _: Int, _: Float? -> },
        )
        try {
            lookups.begin(1)
            lookups.launch(1, trackUri(1))
            withTimeout(CASE_LIMIT_MS) {
                while (!opened.contains(1)) {
                    delay(POLL_MS)
                }
            }
            lookups.begin(2)
            lookups.launch(2, trackUri(2))
            withTimeout(CASE_LIMIT_MS) {
                while (!opened.contains(2)) {
                    delay(POLL_MS)
                }
            }
            assertTrue("both songs are measured at once", opened.containsAll(listOf(1, 2)))
        } finally {
            releaseMeasurements.complete(Unit)
            scope.cancel()
        }
    }
}
