// Cases of the per-file logcat tags of the track actions and the trash flow.

// What:     `package dev.monochromatic.musicplayer` places these cases beside the code that writes the log lines.
// Why:      The log entries are read from Robolectric's ShadowLog in the same package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` and ApplicationProvider give the case an app context.
// Why:      The trash startup sweep reads the cache directory from the context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import android.content.Context
import androidx.test.core.app.ApplicationProvider

// What:     `import java.io.File` creates the trash cache folder the purge sweeps.
// Why:      The trash flow logs only when its cache folder exists.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "java/io";
// ```
import java.io.File

// What:     `import org.junit.Assert.assertTrue` reports a missing log entry with every captured line.
// Why:      A wrong tag makes the filtered list empty and the failure names what was logged instead.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Before` clears the captured log before each case.
// Why:      Earlier cases' lines must not satisfy a tag check.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Before

// What:     `import org.junit.Test` marks each case as a JUnit test.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` and Robolectric load the Android Log implementation.
// Why:      `android.util.Log` is a framework class and raises under plain JVM tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RunWith, RobolectricTestRunner } from "robolectric";
// ```
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowLog

/** Longest run of one case in milliseconds. */
private const val CASE_LIMIT_MS: Long = 10_000L

/** Log tag the track menu actions must write under. */
private const val TRACK_ACTION_LOG_TAG: String = "TrackActions"

/** Log tag the trash flow must write under. */
private const val TRASH_FLOW_LOG_TAG: String = "TrashFlow"

/** Log tag the app-wide shared logger uses and these files must not use as their own tag. */
private const val SHARED_LOG_TAG: String = "MusicPlayer"

/** Message fragment of the shuffle action's log line. */
private const val SHUFFLE_LOG_FRAGMENT: String = "shuffle from here"

/** Message fragment of the trash startup sweep's log line. */
private const val PURGE_LOG_FRAGMENT: String = "startup sweep removed="

// What:     `class TrackActionLogTagTest` holds the two per-file tag cases.
// Why:      A tag passed only in the message text cannot be found by a logcat tag filter, which is what the files promise.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("track action and trash flow log tags", () => { /* cases */ });
// ```
@RunWith(RobolectricTestRunner::class)
class TrackActionLogTagTest {
    /** Application context the trash sweep reads its cache folder from. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case with an empty captured log. */
    @Before
    fun clearLogs() {
        ShadowLog.clear()
    }

    /** The track menu action logger writes under TrackActions, not the shared app tag. */
    @Test(timeout = CASE_LIMIT_MS)
    fun trackActionsLogUnderTheirOwnTag() {
        /** Controller over a fake engine, whose playback starts the shuffle action logs. */
        val controller = PlayerController(FakeAudioEngine())
        shuffleFromHere(controller, 0)
        /** Captured lines written under the TrackActions tag. */
        val trackLines = ShadowLog.getLogs().filter { line -> line.tag == TRACK_ACTION_LOG_TAG }
        assertTrue(
            "no TrackActions line found; logged " + ShadowLog.getLogs().joinToString(separator = "\n") { line ->
                line.tag + ": " + line.msg
            },
            trackLines.any { line ->
                line.msg.contains(SHUFFLE_LOG_FRAGMENT) && !line.msg.startsWith(TRACK_ACTION_LOG_TAG + " ")
            },
        )
        assertTrue(
            "the shared MusicPlayer tag must not carry the track action line",
            ShadowLog.getLogs().none { line -> line.tag == SHARED_LOG_TAG && line.msg.contains(SHUFFLE_LOG_FRAGMENT) },
        )
    }

    /** The trash flow logger writes under TrashFlow, not the shared app tag. */
    @Test(timeout = CASE_LIMIT_MS)
    fun trashFlowLogsUnderItsOwnTag() {
        /** Trash cache folder the startup sweep removes. */
        val trashFolder = File(context.cacheDir, "trash")
        trashFolder.mkdirs()
        purgeTrashCopies(context)
        /** Captured lines written under the TrashFlow tag. */
        val trashLines = ShadowLog.getLogs().filter { line -> line.tag == TRASH_FLOW_LOG_TAG }
        assertTrue(
            "no TrashFlow line found; logged " + ShadowLog.getLogs().joinToString(separator = "\n") { line ->
                line.tag + ": " + line.msg
            },
            trashLines.any { line ->
                line.msg.contains(PURGE_LOG_FRAGMENT) && !line.msg.startsWith(TRASH_FLOW_LOG_TAG + " ")
            },
        )
        assertTrue(
            "the shared MusicPlayer tag must not carry the trash flow line",
            ShadowLog.getLogs().none { line -> line.tag == SHARED_LOG_TAG && line.msg.contains(PURGE_LOG_FRAGMENT) },
        )
    }
}
