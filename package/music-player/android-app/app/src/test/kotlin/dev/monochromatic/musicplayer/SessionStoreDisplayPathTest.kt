// The store keeps the display path the library showed for the selected track beside its URI (D86): a Play request
// that reaches a restarted service before any scan names the track it resumes from that saved text, and a store
// written before the field existed loads with none.

// What:     `package dev.monochromatic.musicplayer` places this test beside `SessionStore`, which it drives.
// Why:      The store opens an Android preference file, so the cases run under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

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

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure session value.
// Why:      The cases save one and read it back.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `import org.junit.Assert.assertEquals` brings the equality assertion.
// Why:      The saved text and its absence are compared by value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Before` marks the method that runs before each case.
// Why:      Every case starts from an empty preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Before

// What:     `import org.junit.Test` marks the methods JUnit runs.
// Why:      The Gradle unit-test task discovers only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches a runner to the class.
// Why:      The store reads `SharedPreferences`, which only Robolectric provides off a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // (a test harness decorator)
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` brings the runner that fakes the Android framework.
// Why:      Without it the preference file cannot be opened on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

/** Verifies the saved display path of the selected track survives a save, and reads null from an older store. */
@RunWith(RobolectricTestRunner::class)
class SessionStoreDisplayPathTest {
    /** Application context whose preference file the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case from an empty preference file. */
    @Before
    fun emptyThePreferenceFile() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
    }

    /** The saved session keeps the display path beside the track's URI. */
    @Test
    fun theSavedDisplayPathRoundTrips() {
        val prevSeal = SessionStore.sealBytes
        val prevOpen = SessionStore.openBytes
        SessionStore.sealBytes = { _, plain -> plain.reversedArray() }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
        try {
            SessionStore.save(
                context,
                Session(
                    selected = "content://invented/beta/3",
                    selectedDisplay = "Beta/Three.mp3",
                    positionSecs = 5.461,
                ),
            )
            SessionStore.awaitPendingSaves()
            /** The session read back from the store. */
            val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            assertEquals(null, prefs.getString("selected", null))
            assertEquals(null, prefs.getString("selected_display", null))
            val loaded: Session = SessionStore.load(context)
            assertEquals("content://invented/beta/3", loaded.selected)
            assertEquals("Beta/Three.mp3", loaded.selectedDisplay)
        } finally {
            SessionStore.sealBytes = prevSeal
            SessionStore.openBytes = prevOpen
        }
    }

    /** A store written before the field existed loads that field as null, so the URI is all the resume has. */
    @Test
    fun anOlderStoreLoadsWithNoDisplayPath() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString("selected", "content://invented/beta/3")
            .putLong("position_bits", 5.461.toRawBits())
            .commit()
        /** The session read from the older store. */
        val loaded: Session = SessionStore.load(context)
        assertEquals("content://invented/beta/3", loaded.selected)
        assertEquals(null, loaded.selectedDisplay)
    }

    /** Names of the preference file and keys, spelled out so a rename in the store fails here. */
    private companion object {
        /** Name of the preference file of the session. */
        const val PREFS_NAME: String = "session"
    }
}
