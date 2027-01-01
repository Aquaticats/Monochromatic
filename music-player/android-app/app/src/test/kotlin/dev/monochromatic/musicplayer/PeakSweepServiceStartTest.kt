// Wiring case of the sweep service's start command: two starts in a row before the first coroutine runs launch one
// sweep, not two.

// What:     `package dev.monochromatic.musicplayer` places this case beside the service it drives.
// Why:      The service is internal to this package and the test sets its internal launch dispatcher.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Intent` constructs the start command's intent.
// Why:      `onStartCommand` reads the retry flag from this intent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Intent } from "android/content";
// ```
import android.app.ForegroundServiceStartNotAllowedException
import android.app.NotificationManager
import android.app.Service
import android.content.Intent
import android.util.Log

// What:     `import kotlinx.coroutines.CoroutineDispatcher` is the base type of the holding dispatcher.
// Why:      The service launches its sweep coroutine on that dispatcher.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CoroutineDispatcher } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.CoroutineDispatcher

// What:     `import org.junit.Assert.assertEquals` compares the launched count with one.
// Why:      The case fails when a second sweep coroutine is launched.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks the case as a JUnit test.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` and `RobolectricTestRunner` load the Android framework for the service.
// Why:      The service calls Android notification and service APIs, so it needs the Robolectric runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runWith, RobolectricTestRunner } from "robolectric";
// ```
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows
import org.robolectric.shadows.ShadowLog

// What:     `import java.util.concurrent.atomic.AtomicInteger` counts dispatches across threads.
// Why:      The dispatcher is called from whichever thread launches the coroutine.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AtomicInteger } from "java/util/concurrent/atomic";
// ```
import java.util.concurrent.atomic.AtomicInteger

/** Longest run of the case in milliseconds, so a hung start command fails instead of stalling the suite. */
private const val CASE_LIMIT_MS: Long = 10_000L

/** Start id of the first start command handed to the service. */
private const val FIRST_START_ID: Int = 1

/** Start id of the second start command, as Android numbers each command separately. */
private const val SECOND_START_ID: Int = 2

// What:     `private class HoldingDispatcher` is a coroutine dispatcher that counts launches and runs none.
// Why:      Holding the launched coroutine queued creates the exact window between the start command's guard and the
//           coroutine body, so the case is deterministic instead of racing a real thread pool.
//
// In TS you'd write (pseudocode):
// ```ts
// class HoldingDispatcher { dispatches = 0; dispatch() { this.dispatches += 1; } }
// ```
private class HoldingDispatcher : CoroutineDispatcher() {
    /** Number of coroutines handed to this dispatcher so far. */
    val dispatches: AtomicInteger = AtomicInteger(0)

    /** Counts one launched coroutine and leaves it queued, so its body never runs in this case. */
    override fun dispatch(context: kotlin.coroutines.CoroutineContext, block: Runnable) {
        dispatches.incrementAndGet()
    }
}

// What:     `class PeakSweepServiceStartTest` groups the service's start dedupe case.
// Why:      Only the real service holds the state that decides whether a repeat start launches a second sweep.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("PeakSweepService start", () => { /* cases */ });
// ```
@RunWith(RobolectricTestRunner::class)
class PeakSweepServiceStartTest {
    /** A refusal of the foreground promotion stops the service, leaves no notice, and remembers the sweep. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRefusedForegroundPromotionStopsTheServiceAndLeavesNoNotification() {
        /** Dispatcher that would count a launched sweep coroutine. */
        val dispatcher = HoldingDispatcher()
        /** Service built and attached as Android builds it for a start command. */
        val service: PeakSweepService = Robolectric.buildService(PeakSweepService::class.java).create().get()
        service.sweepDispatcher = dispatcher
        PeakSweepService.resetStartStateForTests()
        ShadowLog.clear()
        /** Platform refusal the service meets when it promotes itself in the background. */
        val refusal = ForegroundServiceStartNotAllowedException("invented startForeground refusal")
        Shadows.shadowOf(service).setThrowInStartForeground(refusal)
        try {
            /** Answer to Android's start command, which must not let the exception escape. */
            val answer: Int = service.onStartCommand(
                Intent(service, PeakSweepService::class.java),
                0,
                FIRST_START_ID,
            )
            assertEquals(Service.START_NOT_STICKY, answer)
            assertEquals("a refused promotion launches no sweep", 0, dispatcher.dispatches.get())
            /** Robolectric shadow recording the service's lifecycle and foreground state. */
            val shadow = Shadows.shadowOf(service)
            assertTrue("the refused service stops itself", shadow.isStoppedBySelf)
            assertTrue("the refused service leaves the foreground stopped", shadow.isForegroundStopped)
            assertTrue(
                "the refused service leaves no analysis notification",
                service.getSystemService(NotificationManager::class.java).activeNotifications.isEmpty(),
            )
            assertTrue("the refused sweep waits for an allowed moment", PeakSweepService.hasDeferredRetry())
            /** Warning line the service logged for the refused promotion. */
            val warning = ShadowLog.getLogs().firstOrNull { line ->
                line.tag == "PeakSweep" && line.type == Log.WARN &&
                    line.msg.contains("PeakSweepService could not enter the foreground")
            }
            assertNotNull("the refused promotion was logged", warning)
            assertTrue("the log holds the caught refusal", warning?.throwable === refusal)
        } finally {
            service.onDestroy()
            PeakSweepService.resetStartStateForTests()
        }
    }

    /** A repeat start before the first coroutine runs must launch only one sweep coroutine. */
    @Test(timeout = CASE_LIMIT_MS)
    fun twoStartCommandsBeforeTheCoroutineRunsLaunchOneSweep() {
        /** Dispatcher that holds the sweep coroutine queued while the case sends both start commands. */
        val dispatcher = HoldingDispatcher()
        /** Service built and attached as Android builds it for a start command. */
        val service: PeakSweepService = Robolectric.buildService(PeakSweepService::class.java).create().get()
        service.sweepDispatcher = dispatcher
        try {
            /** Intent shared by both start commands, asking for no retry of earlier failures. */
            val intent = Intent(service, PeakSweepService::class.java)
            service.onStartCommand(intent, 0, FIRST_START_ID)
            service.onStartCommand(intent, 0, SECOND_START_ID)
            assertEquals("sweep coroutines launched by two start commands", 1, dispatcher.dispatches.get())
        } finally {
            service.onDestroy()
        }
    }
}
