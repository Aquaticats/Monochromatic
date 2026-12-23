// Host-JVM case of the memory-limit sizes native call.
// The host library is the Rust crate built for the Robolectric test JVM, not the device APK.

// What:     `package dev.monochromatic.musicplayer` places this test beside TruePeakGain and NativeBridge.
// Why:      The test calls the same Kotlin sizes function Settings calls through the host native library.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module namespace comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import org.junit.Assert.assertTrue` brings JUnit's boolean assertion helper.
// Why:      The case checks that the two whole-MB sizes stay in the settings range.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertTrue } from "test";
// ```
import dev.monochromatic.musicplayer.core.automaticTrackLevelMemoryLimitMb
import dev.monochromatic.musicplayer.core.deliverNewestMemoryLimit
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks the method as a JUnit case.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches the Robolectric runner to the class.
// Why:      Robolectric provides the Android runtime classes the app's Kotlin object references at load.
//
// In TS you'd write (pseudocode):
// ```ts
// // Choose the host runtime that provides platform globals.
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` is the JUnit runner that supplies Android classes.
// Why:      This is the same host-JVM setup the shared bindings test uses to load the host native library.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

/// Highest automatic memory limit in whole megabytes, matching `cache_budget::CAP_MAX`.
private const val MAX_AUTOMATIC_MEGABYTES: Int = 100

/// Smallest allowed chosen memory limit in whole megabytes, matching `cache_budget::CAP_MIN`.
private const val MIN_CHOSEN_MEGABYTES: Int = 1

/** Longest the stand-in for the creating thread keeps the lock, so a call that waits for it fails instead of hanging. */
private const val LOCK_HELD_AT_MOST_SECONDS: Long = 5L

/// Host-JVM cases of the memory-limit sizes call.
@RunWith(RobolectricTestRunner::class)
class TruePeakGainMemoryLimitTest {
    /** The sizes call answers whole-MB automatic and largest values without a cache service. */
    @Test(timeout = 60_000)
    fun memoryLimitSizesAnswerAutomaticAndLargestWholeMegabytesWithoutAService() {
        // What:     Read the two sizes through the Kotlin function Settings calls.
        // Why:      The native sizes export runs on the host library before any service handle exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sizes = TruePeakGain.memoryLimitSizesMegabytes();
        // ```
        /** Automatic whole-MB size and largest allowed whole-MB size returned by the native budget. */
        val sizes: Pair<Int, Int> = TruePeakGain.memoryLimitSizesMegabytes()
        /** Whole-MB Automatic size shown as the default. */
        val automaticMb: Int = sizes.first
        /** Whole-MB largest size a person may choose. */
        val largestMb: Int = sizes.second
        // What:     Check the automatic size is one to one hundred whole megabytes.
        // Why:      The shared rule is min(100 MB, device RAM / 128) and any host answering has at least one MB.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assertTrue(automaticMb >= 1 && automaticMb <= 100);
        // ```
        assertTrue(
            "automatic size $automaticMb MB must be between $MIN_CHOSEN_MEGABYTES and $MAX_AUTOMATIC_MEGABYTES MB",
            automaticMb in MIN_CHOSEN_MEGABYTES..MAX_AUTOMATIC_MEGABYTES,
        )
        // What:     Check the largest choice is at least the automatic size and the one-MB minimum.
        // Why:      Settings clamps typed numbers between one MB and the device's total memory in whole MB.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assertTrue(largestMb >= automaticMb && largestMb >= 1);
        // ```
        assertTrue(
            "largest size $largestMb MB must be at least the automatic $automaticMb MB and one MB",
            largestMb >= automaticMb && largestMb >= MIN_CHOSEN_MEGABYTES,
        )
    }

    /** Automatic as Settings shows it is the size the cache really takes, for this machine's own memory. */
    @Test(timeout = 60_000)
    fun settingsShowsTheAutomaticSizeTheCacheTakes() {
        /** Automatic size and device memory in whole MB, as the native cache budget answers them. */
        val (automaticMb: Int, deviceMemoryMb: Int) = TruePeakGain.memoryLimitSizesMegabytes()
        assertEquals(automaticMb, automaticTrackLevelMemoryLimitMb(deviceMemoryMb = deviceMemoryMb))
    }

    /** A limit chosen while another thread creates the cache returns at once: creation holds this object's lock. */
    @Test(timeout = 60_000)
    fun aLimitDoesNotWaitForACacheThatIsBeingCreated() {
        /** Opens once the other thread holds the lock. */
        val held = CountDownLatch(1)
        /** Lets the other thread give the lock back. */
        val release = CountDownLatch(1)
        /** Whether the lock was given back because the call had returned, and not because the wait ran out. */
        val returnedWhileHeld = AtomicBoolean(false)
        /** Stands for the worker that creates the cache. */
        val creator = Thread {
            synchronized(TruePeakGain) {
                held.countDown()
                returnedWhileHeld.set(release.await(LOCK_HELD_AT_MOST_SECONDS, TimeUnit.SECONDS))
            }
        }
        creator.start()
        held.await()
        TruePeakGain.setMemoryLimit(megabytes = null)
        release.countDown()
        creator.join()
        assertTrue("the limit waited for the lock that creating the cache holds", returnedWhileHeld.get())
    }

    /** A cache that opened under an older limit gets the newest one, also when it changes during the send. */
    @Test
    fun aLimitChosenDuringTheCreationReachesTheCache() {
        /** Limit chosen last, which the first send changes once more. */
        var newest = 32
        /** Limits the cache was handed, in order. */
        val sent = mutableListOf<Int>()
        deliverNewestMemoryLimit(
            openedWith = 0,
            newest = { newest },
            send = { limitMb ->
                sent += limitMb
                newest = 64
            },
        )
        assertEquals(listOf(32, 64), sent)
    }

    /** A cache that opened under the newest limit is sent nothing. */
    @Test
    fun anUnchangedLimitIsNotSentAgain() {
        /** Limits the cache was handed, in order. */
        val sent = mutableListOf<Int>()
        deliverNewestMemoryLimit(openedWith = 32, newest = { 32 }, send = { limitMb -> sent += limitMb })
        assertEquals(emptyList<Int>(), sent)
    }
}
