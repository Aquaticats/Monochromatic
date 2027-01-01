// Cases of the session save that never wait: the save returns while the cache actor is still sealing, a newer capture
// replaces one still waiting, and an unchanged selection is written without asking the actor at all.

// What:     `package dev.monochromatic.musicplayer` places this test beside `SessionStore`, whose background writer
//           it drives.
// Why:      the store's sealing hook and pending-save wait are internal to this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `import android.content.Context` supplies the context whose preference file the cases read.
// Why:      `SessionStore` resolves its preference file from a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import androidx.test.core.app.ApplicationProvider` builds the Robolectric application context.
// Why:      the cases use the app's own private preference storage.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "@androidx/test/core";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure session value the store writes.
// Why:      each case captures one session and then reads the stored values back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `PlaybackMode` is the four-state playback setting the latest capture changes.
// Why:      The replacement case tells the newest capture apart by a stored field that remains in the session.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "./core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode

// What:     `import java.util.concurrent.CountDownLatch` lets one thread signal that the sealing hook was entered.
// Why:      the cases need to know the writer is inside the slow seal before they check the save returned.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch } from "node:worker_threads";
// ```
import java.util.concurrent.CountDownLatch

// What:     `import java.util.concurrent.TimeUnit` bounds every latch wait so a broken writer fails the case.
// Why:      an unbounded wait would hang the whole suite instead of reporting the fault.
//
// In TS you'd write (pseudocode):
// ```ts
// import { setTimeout } from "node:timers";
// ```
import java.util.concurrent.TimeUnit

// What:     `import org.junit.Assert.assertEquals` compares the stored session with the captured one.
// Why:      each case asserts which capture reached the preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { deepStrictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertTrue` checks that the sealing hook ran or did not run.
// Why:      the cached-selection case asserts the actor was never asked to seal again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Before` clears the preference file before each case.
// Why:      a stored selection from an earlier case would change the expected result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "node:test";
// ```
import org.junit.Before

// What:     `import org.junit.Test` marks each method as one case.
// Why:      the JUnit runner discovers the cases by this annotation.
//
// In TS you'd write (pseudocode):
// ```ts
// import { it } from "node:test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches the Robolectric runner to this class.
// Why:      the store opens Android's private preference storage, which Robolectric supplies.
//
// In TS you'd write (pseudocode):
// ```ts
// // test runner configuration
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` runs the cases on the host JVM with Android classes.
// Why:      no emulator is needed to drive `SessionStore`.
//
// In TS you'd write (pseudocode):
// ```ts
// // test runner configuration
// ```
import org.robolectric.RobolectricTestRunner

/** Verifies that a session save returns at once and that the newest capture is the one written. */
@RunWith(RobolectricTestRunner::class)
class SessionStoreBackgroundSaveTest {
    /** Application context whose preference file the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case from an empty preference file. */
    @Before
    fun emptyThePreferenceFile() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
    }

    /** A save returns while the sealing hook is still blocked, and the captured values reach the file later. */
    @Test
    fun aSaveReturnsWhileSealingIsBlocked() {
        /** Sealing hook before the case swapped it. */
        val previousSeal = SessionStore.sealBytes
        /** Opening hook before the case swapped it. */
        val previousOpen = SessionStore.openBytes
        /** Opened when the writer thread enters the slow seal. */
        val enteredSeal = CountDownLatch(1)
        /** Released to let the blocked seal return. */
        val releaseSeal = CountDownLatch(1)
        SessionStore.sealBytes = { _, plain ->
            enteredSeal.countDown()
            releaseSeal.await(5, TimeUnit.SECONDS)
            plain.reversedArray()
        }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
        try {
            /** Monotonic time just before the save call, in nanoseconds. */
            val startedAt: Long = System.nanoTime()
            SessionStore.save(context, playSession(selected = FIRST_URI, positionSecs = FIRST_POSITION))
            /** Elapsed time of the save call alone, in milliseconds. */
            val saveCallMs: Long = TimeUnit.NANOSECONDS.toMillis(System.nanoTime() - startedAt)
            assertTrue("the save call returned in ${saveCallMs} ms while sealing was blocked", saveCallMs < RETURN_LIMIT_MS)
            assertTrue("the writer entered the sealing hook", enteredSeal.await(5, TimeUnit.SECONDS))
        } finally {
            releaseSeal.countDown()
        }
        try {
            assertTrue("the background writer finished", SessionStore.awaitPendingSaves(limitMs = 5_000L))
            assertEquals(FIRST_POSITION, SessionStore.read(context).session.positionSecs, 0.0)
            assertEquals(FIRST_URI, SessionStore.load(context).selected)
        } finally {
            SessionStore.sealBytes = previousSeal
            SessionStore.openBytes = previousOpen
        }
    }

    /** A newer capture made while an older seal runs wins and is the only one left in the preference file. */
    @Test
    fun aNewerCaptureReplacesTheOneStillWaiting() {
        /** Sealing hook before the case swapped it. */
        val previousSeal = SessionStore.sealBytes
        /** Opened when the writer thread enters the slow seal of the first capture. */
        val enteredSeal = CountDownLatch(1)
        /** Released to let the first seal finish. */
        val releaseSeal = CountDownLatch(1)
        /** Number of seals the writer ran. */
        var seals: Int = 0
        SessionStore.sealBytes = { _, plain ->
            seals += 1
            if (seals == 1) {
                enteredSeal.countDown()
                releaseSeal.await(5, TimeUnit.SECONDS)
            }
            plain.reversedArray()
        }
        try {
            SessionStore.save(context, playSession(selected = FIRST_URI, positionSecs = FIRST_POSITION))
            assertTrue("the writer entered the first seal", enteredSeal.await(5, TimeUnit.SECONDS))
            SessionStore.save(
                context,
                playSession(selected = SECOND_URI, positionSecs = SECOND_POSITION),
            )
            SessionStore.save(
                context,
                playSession(selected = null, positionSecs = 0.0, playbackMode = NEWEST_MODE),
            )
            assertTrue(
                "the newest capture is in memory before the older seal returns",
                SessionStore.read(context).session.playbackMode == NEWEST_MODE,
            )
            releaseSeal.countDown()
            assertTrue("the background writer finished", SessionStore.awaitPendingSaves(limitMs = 5_000L))
            assertEquals(
                "the older seal did not overwrite the newer capture's position",
                0.0,
                SessionStore.read(context).session.positionSecs,
                0.0,
            )
            assertEquals("the older seal did not restore its selection", null, SessionStore.read(context).sealedSelection)
            assertEquals(NEWEST_MODE, SessionStore.load(context).playbackMode)
        } finally {
            releaseSeal.countDown()
            SessionStore.sealBytes = previousSeal
        }
    }

    /** A selection the cache already opened is saved again with its stored sealed text and no seal call. */
    @Test
    fun anUnchangedKnownSelectionSavesWithoutAskingTheActor() {
        /** Sealing hook before the case swapped it. */
        val previousSeal = SessionStore.sealBytes
        /** Opening hook before the case swapped it. */
        val previousOpen = SessionStore.openBytes
        /** Number of seal calls the save made. */
        var sealCalls: Int = 0
        /** Sealed bytes the cache opened for the saved selection. */
        val sealed: ByteArray = byteArrayOf(1, 2, 3, 4)
        /** Plaintext bytes those sealed bytes carried. */
        val plaintext: ByteArray = "$KNOWN_URI\n$KNOWN_DISPLAY".toByteArray(Charsets.UTF_8)
        SessionStore.openBytes = { _, _ -> plaintext }
        SessionStore.sealBytes = { _, plain ->
            sealCalls += 1
            plain.reversedArray()
        }
        try {
            context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
                .putString(KEY_SELECTED_SEALED, android.util.Base64.encodeToString(sealed, android.util.Base64.NO_WRAP))
                .commit()
            SessionStore.rememberSealedSelection(sealed = sealed, plaintext = plaintext)
            SessionStore.save(
                context,
                playSession(selected = KNOWN_URI, selectedDisplay = KNOWN_DISPLAY, positionSecs = SAVED_POSITION),
            )
            assertEquals(
                "the unchanged selection is in memory before the save returns",
                SAVED_POSITION,
                SessionStore.read(context).session.positionSecs,
                0.0,
            )
            assertTrue("the background writer finished", SessionStore.awaitPendingSaves(limitMs = 5_000L))
            assertEquals("the actor was asked to seal nothing", 0, sealCalls)
            assertEquals(KNOWN_URI, SessionStore.load(context).selected)
            assertEquals(KNOWN_DISPLAY, SessionStore.load(context).selectedDisplay)
            assertEquals(SAVED_POSITION, SessionStore.read(context).session.positionSecs, 0.0)
        } finally {
            SessionStore.sealBytes = previousSeal
            SessionStore.openBytes = previousOpen
        }
    }

    /** The service saves on task removal and on destroy before it releases the session's player. */
    @Test
    fun theServiceSavesTheSessionWhenItsTaskIsRemovedAndWhenItEnds() {
        /** PlaybackService source text. */
        val service: String = playbackServiceSource()
        /** Index of the task-removal declaration line itself, never a comment mentioning it. */
        val taskRemoved: Int = service.indexOf("\n    override fun onTaskRemoved(")
        assertTrue("PlaybackService declares onTaskRemoved", taskRemoved >= 0)
        /** Source from the task-removal declaration to the end of the file. */
        val taskRemovedBody: String = service.substring(taskRemoved)
        assertTrue(
            "onTaskRemoved saves the session before forwarding to the base service",
            taskRemovedBody.indexOf("saveSession(leavingFront = true)") in 0 until taskRemovedBody.indexOf("super.onTaskRemoved"),
        )
        /** Index of the service destruction declaration line itself. */
        val onDestroy: Int = service.indexOf("\n    override fun onDestroy(")
        assertTrue("PlaybackService declares onDestroy", onDestroy >= 0)
        /** Source from the destruction declaration to the end of the file. */
        val onDestroyBody: String = service.substring(onDestroy)
        assertTrue(
            "onDestroy saves the session before it releases the player",
            onDestroyBody.indexOf("saveSession(leavingFront = true)") in 0 until onDestroyBody.indexOf("player.release()"),
        )
    }

    /** Reads PlaybackService.kt wherever Gradle starts the test JVM. */
    private fun playbackServiceSource(): String {
        /** Path below the Android app module of the source file. */
        val tail: String = "src/main/kotlin/dev/monochromatic/musicplayer/PlaybackService.kt"
        /** Candidate roots, from the app module down to the repository root. */
        val roots: List<String> = listOf("", "app/", "package/music-player/android-app/", "package/music-player/android-app/app/")
        /** Current directory while walking up to find the source file. */
        var dir: java.io.File? = java.io.File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (dir != null) {
            for (root in roots) {
                /** Candidate source file under this root. */
                val file = java.io.File(dir, root + tail)
                if (file.isFile) {
                    return file.readText()
                }
            }
            dir = dir.parentFile
        }
        error("the source file $tail was not found above ${System.getProperty("user.dir")}")
    }

    /** Names of the preference file and the invented track values, spelled out so a rename fails here. */
    private companion object {
        /** Name of the preference file of the session. */
        const val PREFS_NAME: String = "session"

        /** URI of the second track the cases save. */
        const val SECOND_URI: String = "content://invented/save/second"

        /** URI of the first track the cases save. */
        const val FIRST_URI: String = "content://invented/save/first"

        /** URI of the track whose sealed selection the cache already opened. */
        const val KNOWN_URI: String = "content://invented/save/known"

        /** Display path of the known selection. */
        const val KNOWN_DISPLAY: String = "Save/Known.mp3"

        /** Resume position saved with the known selection, in seconds. */
        const val SAVED_POSITION: Double = 42.5

        /** Resume position of the first capture, in seconds. */
        const val FIRST_POSITION: Double = 1.5

        /** Resume position of the newer capture, in seconds. */
        const val SECOND_POSITION: Double = 99.25

        /** Playback mode of the newest capture of the replacement case. */
        val NEWEST_MODE: PlaybackMode = PlaybackMode.SHUFFLE_PAGE

        /** Preference key of the sealed selected track. */
        const val KEY_SELECTED_SEALED: String = "selected_sealed"

        /** Longest accepted duration of the save call itself, in milliseconds. */
        const val RETURN_LIMIT_MS: Long = 500L
    }
}
