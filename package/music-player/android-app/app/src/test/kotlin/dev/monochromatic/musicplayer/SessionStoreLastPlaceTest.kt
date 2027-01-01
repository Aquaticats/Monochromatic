// What:     `package ...musicplayer` places these tests beside the code they check.
// Why:      The tests use the app's internal classes, which only this package sees.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     Android's application context.
// Why:      The store opens the preference file through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     Hands a test the application context.
// Why:      Robolectric supplies it on the host.
//
// In TS you'd write (pseudocode):
// ```ts
// const context = testContext();
// ```
import androidx.test.core.app.ApplicationProvider

// What:     The record of one save.
// Why:      It is what round-trips.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     Equality assertion.
// Why:      Stored values are compared.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     Runs before each case.
// Why:      Each case starts from an empty file.
//
// In TS you'd write (pseudocode):
// ```ts
// beforeEach(clear);
// ```
import org.junit.Before

// What:     Marker of one case.
// Why:      The runner finds the cases by it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

// What:     Names the runner of a test class.
// Why:      The class needs Robolectric's.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment comment
// ```
import org.junit.runner.RunWith

// What:     Runs JVM tests with a stand-in Android.
// Why:      SharedPreferences needs one.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment: "jsdom"
// ```
import org.robolectric.RobolectricTestRunner

/** The app's own record of when and where its place was written. */
@RunWith(RobolectricTestRunner::class)
class SessionStoreLastPlaceTest {
    /** Robolectric's application context. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    @Before
    fun emptyThePreferenceFile() {
        context.getSharedPreferences("session", Context.MODE_PRIVATE).edit().clear().commit()
    }

    @Test
    fun theLibraryAndTimeRoundTripWithThePosition() {
        val saved = playSession(positionSecs = 5.0, placeLibrary = "mark", placeWrittenAtNanos = 42L)
        SessionStore.save(context, saved)
        val read: Session = SessionStore.read(context).session
        assertEquals(5.0, read.positionSecs, 0.0)
        assertEquals("mark", read.placeLibrary)
        assertEquals(42L, read.placeWrittenAtNanos)
    }

    @Test
    fun aSaveThatKeepsTheStoredSelectionKeepsItsTimeToo() {
        context.getSharedPreferences("session", Context.MODE_PRIVATE).edit().putString("selected_sealed", "AA==").commit()
        context.getSharedPreferences("session", Context.MODE_PRIVATE).edit()
            .putString("place_library", "mark").putLong("place_written_at", 7L).commit()
        SessionStore.save(context, playSession(), keepLockedSelection = true)
        val read: Session = SessionStore.read(context).session
        assertEquals("an older track must not look newer", 7L, read.placeWrittenAtNanos)
        assertEquals("mark", read.placeLibrary)
    }
}
