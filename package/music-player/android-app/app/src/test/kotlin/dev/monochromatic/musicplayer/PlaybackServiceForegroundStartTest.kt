// Cases of the playback service's own foreground-refusal handling and the two moments it retries a deferred sweep.

// What:     `package dev.monochromatic.musicplayer` places this case beside `PlaybackService`, which it guards.
// Why:      the refusal handling helper and the source wiring live in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.app.Service` is a minimal service whose self-stop the helper drives.
// Why:      the helper stops the service that media3 reported could not enter the foreground.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Service } from "android/app";
// ```
import android.app.Service

// What:     `import android.content.Intent` is the argument of the minimal service's bind hook.
// Why:      `Service.onBind` must return a binder or null.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Intent } from "android/content";
// ```
import android.content.Intent

// What:     `import android.os.IBinder` is the nullable binder the minimal service returns.
// Why:      the case only reads the service's stopped flag.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { IBinder } from "android/os";
// ```
import android.os.IBinder

// What:     `import android.util.Log` names the warning level the helper logs at.
// Why:      the case requires the refusal line to be logged.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import java.io.File` locates the source file the wiring case reads.
// Why:      PlaybackService builds the native engine in `onCreate`, which a host JVM cannot construct.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File

// What:     `import org.junit.Assert.assertFalse` checks that a playing service was not stopped.
// Why:      music must go on when Android refuses the foreground.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

// What:     `import org.junit.Assert.assertNotNull` checks the warning line exists.
// Why:      a refusal must leave a trace.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertNotNull

// What:     `import org.junit.Assert.assertTrue` checks the source wiring and the stopped service.
// Why:      both are required guards.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks the case as a JUnit test.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches Robolectric to the class.
// Why:      the helper drives an Android service.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runWith } from "robolectric";
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.Robolectric` builds the minimal Android service.
// Why:      the service records its own stop through Robolectric's shadow.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Robolectric } from "robolectric";
// ```
import org.robolectric.Robolectric

// What:     `import org.robolectric.RobolectricTestRunner` is the host Android runtime.
// Why:      the case runs on the JVM without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.Shadows` reads the service's stopped flag.
// Why:      the helper's stopSelf is the guard against Android's foreground-start timeout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Shadows } from "robolectric";
// ```
import org.robolectric.Shadows

// What:     `import org.robolectric.shadows.ShadowLog` exposes the captured warning line.
// Why:      the helper logs media3's refusal.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ShadowLog } from "robolectric/shadows";
// ```
import org.robolectric.shadows.ShadowLog

// What:     `private class MinimalPlaybackService : Service()` is a service with no binder.
// Why:      the helper only needs stopSelf, so the production service's native engine is not built.
//
// In TS you'd write (pseudocode):
// ```ts
// class MinimalPlaybackService extends Service { onBind() { return null; } }
// ```
private class MinimalPlaybackService : Service() {
    /** No clients bind to this service. */
    override fun onBind(intent: Intent?): IBinder? = null
}

/** Guards the playback service's foreground-refusal stop and its deferred-sweep retry wiring. */
@RunWith(RobolectricTestRunner::class)
class PlaybackServiceForegroundStartTest {
    /** Reads one Kotlin source file of the app, wherever Gradle starts the test JVM. */
    private fun source(relative: String): String {
        /** The source path below the Android app module. */
        val tail = "src/main/kotlin/dev/monochromatic/musicplayer/" + relative
        /** Candidate roots, from the app module down to the repository root. */
        val roots = listOf("", "app/", "package/music-player/android-app/", "package/music-player/android-app/app/")
        /** The first directory that holds the source file. */
        var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (dir != null) {
            for (root in roots) {
                /** The source file under this candidate root. */
                val file = File(dir, root + tail)
                if (file.isFile) {
                    return file.readText()
                }
            }
            dir = dir.parentFile
        }
        error("the source file $tail was not found above ${System.getProperty("user.dir")}")
    }

    /** media3's refusal is logged and stops the started playback service so its deadline is cleared. */
    @Test
    fun aForegroundRefusalLogsAndStopsThePlaybackService() {
        /** Service the helper stops. */
        val service: MinimalPlaybackService = Robolectric.buildService(MinimalPlaybackService::class.java).create().get()
        ShadowLog.clear()
        stopPlaybackServiceAfterForegroundRefusal(service = service, playing = false)
        assertTrue("the refused playback service stops itself", Shadows.shadowOf(service).isStoppedBySelf)
        /** Warning line the helper logged for media3's refusal. */
        val warning = ShadowLog.getLogs().firstOrNull { line ->
            line.tag == LOG_TAG && line.type == Log.WARN &&
                line.msg.contains("PlaybackService could not enter the foreground")
        }
        assertNotNull("media3's refusal was logged", warning)
    }

    /** Music that plays goes on when Android refuses the foreground. */
    @Test
    fun aForegroundRefusalWhileMusicPlaysLeavesTheServiceRunning() {
        /** Service that plays while the refusal arrives. */
        val service: MinimalPlaybackService = Robolectric.buildService(MinimalPlaybackService::class.java).create().get()
        stopPlaybackServiceAfterForegroundRefusal(service = service, playing = true)
        assertFalse("the playing service goes on", Shadows.shadowOf(service).isStoppedBySelf)
    }

    /** Keeps only the code lines of [source], dropping comment lines so a comment cannot satisfy a guard check. */
    private fun codeOnly(source: String): String = source.lines()
        .filterNot { line ->
            /** Trimmed start of the line. */
            val trimmed: String = line.trimStart()
            trimmed.startsWith("//") || trimmed.startsWith("/*") || trimmed.startsWith("*")
        }
        .joinToString(separator = "\n")

    /** PlaybackService handles media3's refusal and retries a deferred sweep on foreground and while playing. */
    @Test
    fun playbackServiceHandlesTheRefusalAndRetriesTheSweepAtAllowedMoments() {
        /** PlaybackService code text without comments. */
        val service: String = codeOnly(source("PlaybackService.kt"))
        assertTrue(
            "PlaybackService installs media3's foreground-refusal listener",
            service.contains("setListener(\n            object : MediaSessionService.Listener {"),
        )
        assertTrue(
            "the listener overrides media3's foreground-refusal callback",
            service.contains("override fun onForegroundServiceStartNotAllowedException()"),
        )
        assertTrue(
            "the listener stops the refused playback service",
            service.contains("stopPlaybackServiceAfterForegroundRefusal(") &&
                service.contains("playing = session?.player?.playWhenReady == true"),
        )
        /** Start of `rescanOnForeground`'s body in the code. */
        val foregroundStart: Int = service.indexOf("fun rescanOnForeground() {")
        assertTrue("PlaybackService defines rescanOnForeground", foregroundStart >= 0)
        /** First deferred retry inside `rescanOnForeground`, or -1. */
        val foregroundRetry: Int = service.indexOf("retryDeferredAnalysis()", foregroundStart)
        /** First rescan plan check inside `rescanOnForeground`, or -1. */
        val foregroundPlan: Int = service.indexOf("if (rescanPlan.foreground", foregroundStart)
        assertTrue(
            "a foreground return retries the deferred sweep first",
            foregroundRetry in (foregroundStart + 1) until foregroundPlan,
        )
        assertTrue(
            "playback notification updates retry the deferred sweep while playback is ongoing",
            Regex(
                """if \(isPlaybackOngoing\(\)\) \{\s*retryDeferredAnalysis\(\)""",
            ).containsMatchIn(service),
        )
        assertTrue(
            "the retry calls the sweep's deferred retry",
            service.contains("PeakSweepService.retryDeferredIfAny(this@PlaybackService, uris)"),
        )
    }
}
