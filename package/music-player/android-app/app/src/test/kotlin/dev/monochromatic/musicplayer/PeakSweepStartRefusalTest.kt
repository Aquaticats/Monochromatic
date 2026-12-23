// Cases of asking for the background measuring while Android refuses a foreground service start: the call never
// throws, the request waits, and one later allowed moment starts it once.

// What:     `package dev.monochromatic.musicplayer` places this case beside the sweep service it drives.
// Why:      the refusal path lives in `PeakSweepService` and its process-wide waiting state.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.Manifest` names the audio-read permission the case grants so the sweep sees a readable
//           library.
// Why:      `startIfNeeded` starts only when a music source can be read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Manifest } from "android";
// ```
import android.Manifest

// What:     `import android.app.Application` is the Robolectric application whose shadow records permissions.
// Why:      the case grants the audio-read permission through its shadow.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Application } from "android/app";
// ```
import android.app.Application

// What:     `import android.app.ForegroundServiceStartNotAllowedException` is Android's refusal of a foreground
//           service start from the background.
// Why:      the stand-in context throws the real exception type the production catch recognises.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ForegroundServiceStartNotAllowedException } from "android/app";
// ```
import android.app.ForegroundServiceStartNotAllowedException

// What:     `import android.content.ComponentName` is the name of the service a successful start answers.
// Why:      the context override returns the base context's own answer.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ComponentName } from "android/content";
// ```
import android.content.ComponentName

// What:     `import android.content.Context` is the app environment handle the sweep start is asked with.
// Why:      the case passes the base context into its refusing wrapper.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.content.ContextWrapper` delegates to a base context while overriding one method.
// Why:      overriding `startForegroundService` makes the platform refusal deterministic on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContextWrapper } from "android/content";
// ```
import android.content.ContextWrapper

// What:     `import android.content.Intent` is the start command handed to `startForegroundService`.
// Why:      the wrapper records the intents it lets through.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Intent } from "android/content";
// ```
import android.content.Intent

// What:     `import android.util.Log` names the warning level the service logs a refusal at.
// Why:      the case requires the caught refusal to be logged with its cause.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import androidx.test.core.app.ApplicationProvider` supplies the Robolectric application context.
// Why:      its private storage and permission shadow are the app's own in the test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import java.io.File` names the ledger file the case removes before each run.
// Why:      a missing ledger reads as empty work, so the invented track is planned fresh.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File

// What:     `import org.junit.Assert.assertEquals` compares the number of started services.
// Why:      the case requires exactly one start after an allowed retry.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertFalse` checks the waiting flag clears.
// Why:      a completed retry must not leave work waiting for another launch.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

// What:     `import org.junit.Assert.assertNotNull` checks the warning line and its cause exist.
// Why:      a swallowed refusal with no log is a defect.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertNotNull

// What:     `import org.junit.Assert.assertTrue` checks the pending flag and start count.
// Why:      the case states both the waiting and the single retry.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Before` runs the case setup before each test.
// Why:      process-wide sweep state and the ledger file start clean.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Before

// What:     `import org.junit.Test` marks the case as a JUnit test.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches Robolectric to the class.
// Why:      `Context`, permissions and `ForegroundServiceStartNotAllowedException` need the Android framework.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runWith } from "robolectric";
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` is the host Android runtime.
// Why:      the case runs on the JVM without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.Shadows.shadowOf` reads the Robolectric application shadow.
// Why:      the shadow grants the audio-read permission.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shadowOf } from "robolectric";
// ```
import org.robolectric.Shadows.shadowOf

// What:     `import org.robolectric.shadows.ShadowLog` exposes the app's captured log lines.
// Why:      the case verifies the logged refusal and its cause.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ShadowLog } from "robolectric/shadows";
// ```
import org.robolectric.shadows.ShadowLog

/** URI of the invented track the sweep plans to measure. */
private const val INVENTED_TRACK_URI: String = "content://invented/album/one.opus"

/** File name of the sealed sweep ledger under the app's private files directory. */
private const val SWEEP_LEDGER_FILE: String = "sweep-ledger.bin"

/** Longest the case may take before failing instead of hanging the suite. */
private const val CASE_LIMIT_MS: Long = 10_000L

// What:     `private class ControlledStartContext(base)` delegates every context call to [base] and answers
//           `startForegroundService` with either a refusal or a recorded start.
// Why:      Robolectric has no setter for startForegroundService refusal, and this wrapper makes the refused and
//           allowed moments deterministic in one sequence.
//
// In TS you'd write (pseudocode):
// ```ts
// class ControlledStartContext extends ContextWrapper {
//   refuse = false; started: Intent[] = [];
//   startForegroundService(intent) { if (this.refuse) throw new ForegroundServiceStartNotAllowedException(); ... }
// }
// ```
private class ControlledStartContext(
    /** Base application context whose storage and permissions are the app's own. */
    base: Context,
) : ContextWrapper(base) {
    /** Whether the next start request is refused as Android refuses a background foreground-service start. */
    var refuseStart: Boolean = false

    /** Intents the wrapper let through to start a service, in the order they were asked for. */
    val startedIntents: MutableList<Intent> = mutableListOf()

    /** Throws the platform refusal while [refuseStart] holds, otherwise records the intent and delegates. */
    override fun startForegroundService(service: Intent): ComponentName? {
        if (refuseStart) {
            throw ForegroundServiceStartNotAllowedException("invented refusal")
        }
        startedIntents.add(service)
        return super.startForegroundService(service)
    }
}

/** Verifies a refused background sweep start does not throw and waits for one allowed moment to start. */
@RunWith(RobolectricTestRunner::class)
class PeakSweepStartRefusalTest {
    /** Application context whose private storage and permissions the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case with clean sweep state, no ledger file, the audio permission, and no earlier logs. */
    @Before
    fun resetState() {
        PeakSweepService.resetStartStateForTests()
        shadowOf(context as Application).grantPermissions(
            Manifest.permission.READ_MEDIA_AUDIO,
            Manifest.permission.READ_EXTERNAL_STORAGE,
        )
        File(context.filesDir, SWEEP_LEDGER_FILE).delete()
        ShadowLog.clear()
    }

    /** A refused start returns without throwing, logs its cause, waits, and starts once when later allowed. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRefusedBackgroundStartWaitsAndStartsOnceWhenAllowed() {
        /** Context whose first start is refused and whose later start is allowed. */
        val controlled = ControlledStartContext(context)
        controlled.refuseStart = true
        // What:     Ask for the sweep while the wrapper refuses the foreground-service start.
        // Why:      before the fix this throws `ForegroundServiceStartNotAllowedException` out of the app.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // PeakSweepService.startIfNeeded(controlled, [INVENTED_TRACK_URI]);
        // ```
        PeakSweepService.startIfNeeded(controlled, listOf(INVENTED_TRACK_URI))
        assertTrue("the refused start is remembered", PeakSweepService.hasDeferredRetry())
        assertTrue("no service started while refused", controlled.startedIntents.isEmpty())
        /** Warning line the service logged for the refused start. */
        val warning = ShadowLog.getLogs().firstOrNull { line ->
            line.tag == "PeakSweep" && line.type == Log.WARN &&
                line.msg.contains("PeakSweepService start refused")
        }
        assertNotNull("the refused start was logged", warning)
        assertTrue(
            "the logged cause is a ForegroundServiceStartNotAllowedException",
            warning?.throwable is ForegroundServiceStartNotAllowedException,
        )
        assertTrue(
            "the logged cause carries the thrown message",
            warning?.throwable?.message == "invented refusal",
        )
        // What:     Allow the start and trigger the allowed-moment retry.
        // Why:      the deferred sweep must start now, exactly once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // controlled.refuseStart = false;
        // PeakSweepService.retryDeferredIfAny(controlled, [INVENTED_TRACK_URI]);
        // ```
        controlled.refuseStart = false
        PeakSweepService.retryDeferredIfAny(controlled, listOf(INVENTED_TRACK_URI))
        assertEquals("the deferred sweep started once", 1, controlled.startedIntents.size)
        assertFalse("the deferred flag cleared after the start", PeakSweepService.hasDeferredRetry())
        // What:     A second allowed trigger must not start the same refused request again.
        // Why:      nothing is measured twice because of the retry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // PeakSweepService.retryDeferredIfAny(controlled, [INVENTED_TRACK_URI]);
        // ```
        PeakSweepService.retryDeferredIfAny(controlled, listOf(INVENTED_TRACK_URI))
        assertEquals("a cleared deferred request starts nothing again", 1, controlled.startedIntents.size)
    }
}
