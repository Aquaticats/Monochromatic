// A session saved by the current Android player reads back whole: playback mode, selected track, gain, resume
// position and the library place.

// What:     `package dev.monochromatic.musicplayer` places this test beside `SessionStore`, which it drives.
// Why:      the store opens an Android preference file, so the case runs under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `import android.content.Context` brings the context type the store takes.
// Why:      `SessionStore` resolves its preference file from a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import androidx.test.core.app.ApplicationProvider` hands out the test application context.
// Why:      Robolectric's application is the store's real context, so the preference file is the real one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.queue.PlaybackMode` brings the stored mode values.
// Why:      the case saves a non-default mode and checks it comes back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "./core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure session value.
// Why:      the case saves one and reads it back.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `import org.junit.Assert.assertEquals` brings the equality assertion.
// Why:      each restored field is compared with what was saved.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Before` marks the method that runs before the case.
// Why:      the case starts from an empty preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Before

// What:     `import org.junit.Test` marks the method JUnit runs.
// Why:      the Gradle unit-test task discovers only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches a runner to the class.
// Why:      the store reads `SharedPreferences`, which only Robolectric provides off a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // (a test harness decorator)
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` brings the runner that fakes the Android framework.
// Why:      without it the preference file cannot be opened on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

/** Verifies that the current session format round-trips every field the player saves. */
@RunWith(RobolectricTestRunner::class)
class SessionStoreCurrentRoundTripTest {
    /** Application context whose preference file the case uses. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts the case from an empty preference file. */
    @Before
    fun emptyThePreferenceFile() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
    }

    /** A session saved by main comes back with its mode, track, gain, position and place. */
    @Test
    fun aSessionSavedByMainReadsBackWhole() {
        /** Sealing hook before the case swapped it. */
        val previousSeal = SessionStore.sealBytes
        /** Opening hook before the case swapped it. */
        val previousOpen = SessionStore.openBytes
        SessionStore.sealBytes = { _, plain -> plain.reversedArray() }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
        try {
            /** Session the current player saves. */
            val saved = playSession(
                selected = "content://invented/beta/3",
                selectedDisplay = "Beta/Three.mp3",
                positionSecs = 123.75,
                playbackMode = PlaybackMode.SHUFFLE_PAGE,
                selectedGain = 0.625f,
                placeLibrary = "library-a",
                placeWrittenAtNanos = 1_700_000_000_000_000_000L,
            )
            SessionStore.save(context, saved)
            SessionStore.awaitPendingSaves()
            assertEquals(saved, SessionStore.load(context))
        } finally {
            SessionStore.sealBytes = previousSeal
            SessionStore.openBytes = previousOpen
        }
    }

    /** Names of the preference file, spelled out so a rename in the store fails here. */
    private companion object {
        /** Name of the preference file of the session. */
        const val PREFS_NAME: String = "session"
    }
}
